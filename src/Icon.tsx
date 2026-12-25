const paths = {
  Summary: "M5 3h14v18l-7-5-7 5z",
  History: "M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v6l4 2",
  Rename: "M3 5h12v3M3 8V5m6 0v14m-4 0h8M19 4v16m-2-16h4m-4 16h4",
  "Clear Note": "M4 16l11-12q1-1 2 0l4 4q1 1 0 2L12 20H8l-4-4zm5-6 7 6M12 20h9",
  "Delete Player": "M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7",
  Add: "M12 4v16M4 12h16",
  Hide: "m5 9 7 7 7-7",
  Unpin: "M8 3h8l-1 7 4 4v1h-1M5 15h9M12 15v7M3 3l18 18",
  Info: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v5M12 7v.5",
  Keyboard: "M2 5h20v14H2zM6 9h.3M10 9h.3M14 9h.3M18 9h.3M8 14h8",
  Edit: "M4 16 16 4a2.8 2.8 0 0 1 4 4L8 20l-5 1zM14 6l4 4",
  Save: "m4 12 5 5L20 6",
  Back: "M20 12H4m7-7-7 7 7 7",
  Copy: "M9 8h11v13H9zM5 16H4V3h11v1",
  Close: "m6 6 12 12M6 18 18 6",
  More: "M5 12h.2M12 12h.2M19 12h.2",
};

export function Icon({ name }: { name: keyof typeof paths }) {
  return <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24"
    stroke="currentColor" fill="none" strokeWidth={name === "More" ? 3.6 : 1.45}
    strokeLinecap="round" strokeLinejoin="round"><path d={paths[name]} /></svg>;
}

export function Pin({ active }: { active: boolean }) {
  return <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24" stroke="currentColor"
    strokeWidth="1.45" strokeLinejoin="round" strokeLinecap="round" fill="none" className={active ? "pinned" : ""}>
    <path d="M8 3h8l-1 7 4 4v1H5v-1l4-4zM12 15v7" />
  </svg>;
}
