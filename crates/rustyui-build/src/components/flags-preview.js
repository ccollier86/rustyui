// Mirror component-local boolean toggles in the standalone design preview.
document.addEventListener("DOMContentLoaded", initializeFlags);

/// Connect each generated flag to the buttons and dependent elements of its owning instance.
function initializeFlags() {
  const flags = new Map();

  /// Return the shared preview record for this instance slot, initially at its authored value.
  function flag(el, token) {
    const ancestry = [];
    if (token.startsWith('r')) {
      for (let node = el; node; node = node.parentElement) {
        if (node.hasAttribute('each')) ancestry.unshift(node.dataset.previewKey || '');
      }
    }
    const depth = Number(/^r(\d+)\//.exec(token)?.[1] || 1);
    const key = JSON.stringify([token, ...ancestry.slice(0, depth)]);
    if (!flags.has(key)) flags.set(key, { value: token.endsWith(":true"), readers: [] });
    return flags.get(key);
  }

  for (const [attribute, property] of [["data-rui-if", "hidden"], ["data-rui-disabled", "disabled"]]) {
    for (const el of document.querySelectorAll("[" + attribute + "]")) {
      const state = flag(el, el.getAttribute(attribute));
      /// Apply the current flag to the same DOM visibility or disabled property used by the native view.
      function update() {
        el[property] = property === "hidden" ? !state.value : state.value;
      }
      state.readers.push(update);
      update();
    }
  }
  for (const button of document.querySelectorAll("[data-rui-toggle]")) {
    const state = flag(button, button.getAttribute("data-rui-toggle"));
    button.addEventListener("click", () => {
      state.value = !state.value;
      state.readers.forEach(update => update());
    });
  }
}
