// The landing workbench turns a hover or focus on a marked line into a trace:
// every line with the same step lights up in both panels, and the note that
// line names opens beside it. Without this script the page still reads as a
// config and a report, it just loses the trace.
(() => {
  const patrol = document.querySelector("[data-patrol]");
  if (!patrol) return;

  const lines = Array.from(patrol.querySelectorAll("[data-step]"));
  const tip = document.getElementById("patrol-tooltip");
  if (!tip) return;

  let active = null;

  const clear = () => {
    active = null;
    patrol.classList.remove("is-tracing");
    for (const line of lines) line.classList.remove("is-live");
    tip.hidden = true;
  };

  const place = (target) => {
    const box = target.getBoundingClientRect();
    const width = tip.offsetWidth;
    const height = tip.offsetHeight;
    let left = box.left + box.width / 2 - width / 2;
    let top = box.top - height - 10;
    if (top < 8) top = box.bottom + 10;
    left = Math.max(8, Math.min(left, window.innerWidth - width - 8));
    top = Math.max(8, Math.min(top, window.innerHeight - height - 8));
    tip.style.left = `${left}px`;
    tip.style.top = `${top}px`;
  };

  const show = (target) => {
    const steps = new Set(target.dataset.step.split(/\s+/));
    patrol.classList.add("is-tracing");
    for (const line of lines) {
      const matches = line.dataset.step
        .split(/\s+/)
        .some((step) => steps.has(step));
      line.classList.toggle("is-live", matches);
    }
    const note = document.getElementById(target.dataset.tip);
    if (!note) {
      tip.hidden = true;
      return;
    }
    tip.replaceChildren(...note.cloneNode(true).childNodes);
    tip.hidden = false;
    place(target);
    active = target;
  };

  for (const line of lines) {
    line.addEventListener("pointerenter", (event) => {
      if (event.pointerType !== "touch") show(line);
    });
    line.addEventListener("pointerleave", (event) => {
      if (event.pointerType === "touch") return;
      if (document.activeElement !== line) clear();
    });
    line.addEventListener("focus", () => show(line));
    line.addEventListener("blur", () => {
      if (!line.matches(":hover")) clear();
    });
  }

  window.addEventListener(
    "scroll",
    () => {
      if (active !== null) place(active);
    },
    { passive: true, capture: true },
  );
  window.addEventListener("resize", clear);
})();
