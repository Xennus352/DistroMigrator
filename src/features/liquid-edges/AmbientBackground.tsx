/** Clean surface: a flat theme tone with one quiet dot grid. No blur, no grain. */
export function AmbientBackground() {
  return (
    <div className="ambient-background" aria-hidden="true">
      <div className="ambient-grid" />
    </div>
  );
}
