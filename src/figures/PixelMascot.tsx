import type { CSSProperties } from "react";

export type PixelVariant = "cat" | "fox" | "penguin" | "bunny" | "frog" | "bear" | "bat" | "duck";
export type PixelPose = "idle" | "wave" | "cheer" | "lean" | "reach" | "lift";
export type PixelHat = "none" | "beanie" | "top" | "cap" | "bucket" | "bow";
export type PixelAccessory = "none" | "scarf" | "umbrella" | "bag" | "glasses" | "ladder" | "crate";
export type PixelTint = "paper" | "ink" | "smudge" | "accent";

export type PixelMascotProps = {
  variant: PixelVariant;
  size?: number;
  pose?: PixelPose;
  run?: boolean;
  flip?: boolean;
  delay?: number;
  tint?: PixelTint;
  accessory?: PixelAccessory;
  hat?: PixelHat;
  className?: string;
  style?: CSSProperties;
  label?: string;
};

type Sprite = {
  src: string;
  raster: boolean;
};

type PoseMap = Record<PixelPose | "run", string>;

const PIXELPETS_CAT: PoseMap = {
  idle: "stand",
  wave: "sit",
  cheer: "stand",
  lean: "lean",
  reach: "sit",
  lift: "stand",
  run: "lean",
};

const PIXELPET_DOG: PoseMap = {
  idle: "stand",
  wave: "happy",
  cheer: "happy",
  lean: "sit",
  reach: "happy",
  lift: "stand",
  run: "run1",
};

const PIXELPET_CAT: PoseMap = {
  idle: "sit",
  wave: "happy",
  cheer: "happy",
  lean: "sit",
  reach: "stand",
  lift: "stand",
  run: "run1",
};

const MICRODUCK: PoseMap = {
  idle: "0-0",
  wave: "0-6",
  cheer: "5-6",
  lean: "4-1",
  reach: "5-3",
  lift: "3-1",
  run: "6-0",
};

const REACHY_MINI: PoseMap = {
  idle: "0-0",
  wave: "5-7",
  cheer: "5-6",
  lean: "2-1",
  reach: "4-3",
  lift: "10-3",
  run: "3-3",
};

const CLAWD: Record<"penguin" | "frog" | "bear", PoseMap> = {
  penguin: {
    idle: "clawd-cool",
    wave: "clawd-waving",
    cheer: "clawd-celebrating",
    lean: "clawd-reading",
    reach: "clawd-lifting",
    lift: "clawd-flexing",
    run: "clawd-running",
  },
  frog: {
    idle: "clawd-smile",
    wave: "clawd-waving",
    cheer: "clawd-happy",
    lean: "clawd-yoga",
    reach: "clawd-lifting",
    lift: "clawd-flexing",
    run: "clawd-running",
  },
  bear: {
    idle: "clawd-idle-living",
    wave: "clawd-waving",
    cheer: "clawd-trophy",
    lean: "clawd-reading",
    reach: "clawd-lifting",
    lift: "clawd-flexing",
    run: "clawd-running",
  },
};

const PNG_URLS = import.meta.glob("./pets/**/*.png", {
  eager: true,
  query: "?url",
  import: "default",
}) as Record<string, string>;

const SVG_SOURCES = import.meta.glob("./pets/clawd/*.svg", {
  eager: true,
  query: "?raw",
  import: "default",
}) as Record<string, string>;

const SVG_URLS: Record<string, string> = Object.fromEntries(
  Object.entries(SVG_SOURCES).map(([path, source]) => [
    path.slice(path.lastIndexOf("/") + 1, -4),
    `data:image/svg+xml;charset=utf-8,${encodeURIComponent(source)}`,
  ]),
);

function pngUrl(name: string): string {
  return PNG_URLS[`./pets/${name}.png`] ?? "";
}

function resolveSprite(variant: PixelVariant, pose: PixelPose, run: boolean): Sprite {
  const key = run ? "run" : pose;
  if (variant === "cat") {
    return { src: pngUrl(`pixelpets/pxpets-cat-${PIXELPETS_CAT[key]}`), raster: true };
  }
  if (variant === "fox") {
    return { src: pngUrl(`pixelpet/pp-dog-${PIXELPET_DOG[key]}`), raster: true };
  }
  if (variant === "bat") {
    return { src: pngUrl(`pixelpet/pp-cat-${PIXELPET_CAT[key]}`), raster: true };
  }
  if (variant === "duck") {
    return { src: pngUrl(`pollen/pollen-duck-${MICRODUCK[key]}`), raster: true };
  }
  if (variant === "bunny") {
    return { src: pngUrl(`pollen/pollen-reachy-${REACHY_MINI[key]}`), raster: true };
  }
  return { src: SVG_URLS[CLAWD[variant][key]] ?? "", raster: false };
}

/** One pet figure rendered from the bundled pixel-pet / Clawd assets. */
export function PixelMascot({
  variant,
  size = 40,
  pose = "idle",
  run = false,
  flip = false,
  delay = 0,
  tint,
  className = "",
  style,
  label,
}: PixelMascotProps) {
  const sprite = resolveSprite(variant, pose, run);
  const isClawd = variant === "penguin" || variant === "frog" || variant === "bear";
  const mergedStyle = {
    width: size,
    height: size,
    ...style,
    "--px-delay": `${delay}s`,
    transform: flip ? "scaleX(-1)" : undefined,
  } as CSSProperties;

  return (
    <span
      className={`pixel-animal ${className}`.trim()}
      style={mergedStyle}
      data-variant={variant}
      data-pose={pose}
      data-run={run ? "true" : undefined}
      data-tint={tint}
      data-raster={sprite.raster ? "true" : "false"}
      data-clawd={isClawd ? "true" : undefined}
      role={label ? "img" : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
    >
      <span className="pixel-actor">
        <span className="pixel-body">
          <span className={`pixel-pose pixel-pose-${pose}`}>
            <img className="pixel-sprite" src={sprite.src} alt="" draggable={false} decoding="async" />
          </span>
        </span>
      </span>
    </span>
  );
}
