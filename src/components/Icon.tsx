/** Filled 16x16 shapes. Drawn as SVG because the matching text symbols come from
 *  a different font on each system and end up smaller than the label. */
const PATHS = {
  gear: "M6.7 3.0L6.8 0.9L9.2 0.9L9.3 3.0L10.6 3.5L12.2 2.1L13.9 3.8L12.5 5.4L13.0 6.7L15.1 6.8L15.1 9.2L13.0 9.3L12.5 10.6L13.9 12.2L12.2 13.9L10.6 12.5L9.3 13.0L9.2 15.1L6.8 15.1L6.7 13.0L5.4 12.5L3.8 13.9L2.1 12.2L3.5 10.6L3.0 9.3L0.9 9.2L0.9 6.8L3.0 6.7L3.5 5.4L2.1 3.8L3.8 2.1L5.4 3.5zM8 5.4a2.6 2.6 0 1 0 0 5.2 2.6 2.6 0 0 0 0-5.2z",
  play: "M3.5 1.8v12.4a.8.8 0 0 0 1.2.7l10-6.2a.8.8 0 0 0 0-1.4l-10-6.2a.8.8 0 0 0-1.2.7z",
  pause: "M3.5 1.5h2.6a.8.8 0 0 1 .8.8v11.4a.8.8 0 0 1-.8.8H3.5a.8.8 0 0 1-.8-.8V2.3a.8.8 0 0 1 .8-.8zM9.9 1.5h2.6a.8.8 0 0 1 .8.8v11.4a.8.8 0 0 1-.8.8H9.9a.8.8 0 0 1-.8-.8V2.3a.8.8 0 0 1 .8-.8z",
  folder: "M1 3.6A1.6 1.6 0 0 1 2.6 2h3.1a1.6 1.6 0 0 1 1.2.5L8.2 4h5.2A1.6 1.6 0 0 1 15 5.6v6.8a1.6 1.6 0 0 1-1.6 1.6H2.6A1.6 1.6 0 0 1 1 12.4z",
  grip: "M3.6 3a1.4 1.4 0 1 0 2.8 0 1.4 1.4 0 1 0-2.8 0zM3.6 8a1.4 1.4 0 1 0 2.8 0 1.4 1.4 0 1 0-2.8 0zM3.6 13a1.4 1.4 0 1 0 2.8 0 1.4 1.4 0 1 0-2.8 0zM9.6 3a1.4 1.4 0 1 0 2.8 0 1.4 1.4 0 1 0-2.8 0zM9.6 8a1.4 1.4 0 1 0 2.8 0 1.4 1.4 0 1 0-2.8 0zM9.6 13a1.4 1.4 0 1 0 2.8 0 1.4 1.4 0 1 0-2.8 0z",
  close: "M3.4 1.9 8 6.5l4.6-4.6 1.5 1.5L9.5 8l4.6 4.6-1.5 1.5L8 9.5l-4.6 4.6-1.5-1.5L6.5 8 1.9 3.4z",
};

export default function Icon({ name }: { name: keyof typeof PATHS }) {
  return (
    <svg className="icon" viewBox="0 0 16 16" aria-hidden="true">
      <path d={PATHS[name]} fillRule="evenodd" />
    </svg>
  );
}
