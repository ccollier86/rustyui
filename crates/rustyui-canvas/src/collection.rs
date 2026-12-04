//! Expand compiled row templates into stable control identities and document-ordered native boxes.
use std::collections::HashSet;

/// The authored control and optional stable model key associated with a native activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Activation {
    /// Index of the button in the compiled template.
    pub control: usize,
    /// Row identity for an action inside an each block.
    pub key: Option<u64>,
}
impl Activation {
    /// Map this native input to a generated action for either a plain page or a collection page.
    pub fn action<A, T: TryFrom<Self>>(self, lookup: impl FnOnce(T) -> Option<A>) -> Option<A> {
        lookup(T::try_from(self).ok()?)
    }
}

impl TryFrom<Activation> for usize {
    type Error = ();
    /// Recover a plain page's control index when the activation carries no row payload.
    fn try_from(value: Activation) -> Result<Self, Self::Error> {
        value.key.is_none().then_some(value.control).ok_or(())
    }
}

/// One live occurrence of an authored node, used by generated layout and paint functions.
pub struct InstanceNode {
    /// Latest model-owned (hidden, disabled) values for this occurrence.
    pub(crate) model: (bool, bool),
    /// Index of the source node.
    pub template: usize,
    /// Omit this box from layout when its compiled visibility condition is false.
    pub hidden: bool,
    /// Suppress input for a control whose compiled disabled condition is true.
    pub disabled: bool,
    /// Live index of the parent.
    pub parent: usize,
    /// Index into the current model slice for a repeated node.
    pub row: usize,
    /// Live control index used for hover and focus, when this node is interactive.
    pub button: Option<usize>,
}

/// A borrowed ordered sequence of row keys, indexed without copying application rows.
pub struct RowKeys<'a> {
    /// Authored collection name used in invalid-data diagnostics.
    pub name: &'static str,
    /// Number of rows in this collection.
    pub len: usize,
    /// Read a stable key from the application's slice.
    pub get: &'a dyn Fn(usize) -> u64,
}
/// Monomorphic generated layout function over live row instances.
pub type CollectionReflow = fn((u32, u32), &[InstanceNode]) -> Result<crate::PageGeometry, String>;
/// Compiled structural information shared by all instances of a collection page.
pub struct CollectionTemplate {
    /// Parent template for each node in preorder. The root uses zero.
    pub parents: &'static [usize],
    /// Exclusive template ranges for each repeated subtree in document order.
    pub repeats: &'static [(usize, usize)],
    /// Template node of each button in document order.
    pub buttons: &'static [usize],
    /// Solve native constraints for the provided occurrence table.
    pub reflow: CollectionReflow,
}
impl CollectionTemplate {
    /// Lay out a newly mounted page before the app supplies any collection rows.
    pub fn empty_layout(&'static self, size: (u32, u32)) -> Result<crate::PageGeometry, String> {
        let rows: Vec<_> = self
            .repeats
            .iter()
            .map(|_| RowKeys {
                name: "",
                len: 0,
                get: &|_| 0,
            })
            .collect();
        let empty = Collection::build(self, &rows)?;
        (self.reflow)(size, &empty.nodes)
    }
}

pub(crate) struct Collection {
    pub template: &'static CollectionTemplate,
    pub keys: std::sync::Arc<Vec<Vec<u64>>>,
    pub revision: Option<u64>,
    pub window: Option<crate::windowed::Window>,
    pub nodes: Vec<InstanceNode>,
    pub buttons: Vec<(Activation, usize)>,
}

impl Collection {
    /// Check model identity without allocating when a redraw only changes a label or hover.
    pub fn matches(&self, template: &'static CollectionTemplate, rows: &[RowKeys<'_>]) -> bool {
        std::ptr::eq(template, self.template)
            && self.keys.len() == rows.len()
            && self.keys.iter().zip(rows).all(|(keys, source)| {
                keys.len() == source.len
                    && keys
                        .iter()
                        .enumerate()
                        .all(|(i, key)| *key == (source.get)(i))
            })
    }
    /// Build and validate a replacement tree before publishing any new geometry or input state.
    pub fn build(
        template: &'static CollectionTemplate,
        rows: &[RowKeys<'_>],
    ) -> Result<Self, String> {
        if template.repeats.len() != rows.len() {
            return Err("collection input count disagrees with its template".into());
        }
        let keys = Self::checked_keys(rows)?;
        Self::mount(template, keys, None)
    }
    /// Snapshot keys and reject duplicates before changing any published layout.
    pub fn checked_keys(rows: &[RowKeys<'_>]) -> Result<std::sync::Arc<Vec<Vec<u64>>>, String> {
        let mut result = Vec::with_capacity(rows.len());
        for source in rows {
            let mut seen = HashSet::with_capacity(source.len);
            let mut keys = Vec::with_capacity(source.len);
            for i in 0..source.len {
                let key = (source.get)(i);
                if !seen.insert(key) {
                    return Err(format!(
                        "duplicate row key {key} in '{}' at index {i}",
                        source.name
                    ));
                }
                keys.push(key);
            }
            result.push(keys);
        }
        Ok(std::sync::Arc::new(result))
    }
    /// Resolve mounted geometry and translate a virtual window into document coordinates.
    pub fn geometry(&self, size: (u32, u32)) -> Result<crate::PageGeometry, String> {
        let mut geometry = (self.template.reflow)(size, &self.nodes)?;
        for pane in &mut geometry.panes {
            let node = &self.nodes[pane.node];
            let groups = self.template.repeats;
            let group = groups.partition_point(|&(_, end)| end <= node.template);
            let key = groups
                .get(group)
                .filter(|&&(start, _)| start <= node.template)
                .map(|_| self.keys[group][node.row]);
            pane.identity = (node.template, key);
        }
        if let Some(w) = &self.window {
            let start = self.template.repeats[0].0;
            for (r, n) in geometry.boxes.iter_mut().zip(&self.nodes) {
                if n.template >= start {
                    r[1] = r[1].saturating_add(w.origin);
                }
            }
            geometry.scroll_y = 0..=w.limit;
        }
        Ok(geometry)
    }
    /// Instantiate the static skeleton and the requested contiguous model range.
    pub fn mount(
        template: &'static CollectionTemplate,
        keys: std::sync::Arc<Vec<Vec<u64>>>,
        window: Option<crate::windowed::Window>,
    ) -> Result<Self, String> {
        let mut next = Self {
            template,
            keys: keys.clone(),
            revision: None,
            window,
            nodes: Vec::new(),
            buttons: Vec::new(),
        };
        let mut latest = vec![0; template.parents.len()];
        let mut cursor = 0;
        for (&(start, end), source) in template.repeats.iter().zip(keys.iter()) {
            if start == 0 || start < cursor || start >= end || end > latest.len() {
                return Err("invalid collection template range".into());
            }
            next.append(cursor..start, 0, None, &mut latest)?;
            let range = next
                .window
                .as_ref()
                .map_or(0..source.len(), |w| w.rows.clone());
            for row in range {
                next.append(start..end, row, Some(source[row]), &mut latest)?;
            }
            cursor = end;
        }
        next.append(cursor..template.parents.len(), 0, None, &mut latest)?;
        Ok(next)
    }
    /// Append nodes for a static span or one keyed row, rebasing parent and control indexes.
    fn append(
        &mut self,
        range: std::ops::Range<usize>,
        row: usize,
        key: Option<u64>,
        latest: &mut [usize],
    ) -> Result<(), String> {
        for template in range {
            let p = self.template.parents[template];
            if template > 0 && p >= template || p >= latest.len() {
                return Err("collection parent must precede its child".into());
            }
            let index = self.nodes.len();
            let button = self
                .template
                .buttons
                .binary_search(&template)
                .ok()
                .map(|control| {
                    let button = self.buttons.len();
                    self.buttons.push((Activation { control, key }, index));
                    button
                });
            self.nodes.push(InstanceNode {
                model: (false, false),
                template,
                parent: latest[p],
                hidden: false,
                disabled: false,
                row,
                button,
            });
            latest[template] = index;
        }
        Ok(())
    }
}
