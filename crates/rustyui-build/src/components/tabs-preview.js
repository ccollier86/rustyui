// Provide browser-preview tab selection and keyboard navigation using the authored ARIA relationships.
document.addEventListener("DOMContentLoaded", initializeTabs);

/// Attach preview-only listeners to each standalone tablist.
function initializeTabs() {
  for (const group of document.querySelectorAll('[role="tablist"]')) {
    const tabs = Array.from(group.querySelectorAll(':scope > [role="tab"]'));
    const initial = tabs.find(tab => tab.getAttribute("aria-selected") === "true");

    /// Show one panel and make its tab the group's sequential focus stop.
    function select(tab) {
      for (const item of tabs) {
        const active = item === tab;
        item.setAttribute("aria-selected", String(active));
        item.tabIndex = active ? 0 : -1;
        document.getElementById(item.getAttribute("aria-controls")).hidden = !active;
      }
    }

    select(initial);
    for (const [index, tab] of tabs.entries()) {
      tab.addEventListener("click", () => select(tab));
      tab.addEventListener("keydown", event => {
        const destinations = { ArrowRight: (index + 1) % tabs.length, ArrowLeft: (index + tabs.length - 1) % tabs.length, Home: 0, End: tabs.length - 1 };
        if (!Object.hasOwn(destinations, event.key)) return;
        event.preventDefault();
        const next = tabs[destinations[event.key]];
        select(next);
        next.focus();
      });
    }
  }
}
