import type { CSSProperties, ReactNode } from "react";
import { OBJECTS, type Accessory, type DoodleKind, type Hat, type Pose, type Shape, type Tint } from "./doodles";
import { PixelMascot, type PixelVariant } from "./PixelMascot";

/** The three wobble filters. Render once, near the app root. */
export function RoughDefs() {
  return (
    <svg width="0" height="0" aria-hidden="true" focusable="false" className="figure-defs">
      <defs>
        {[3, 7, 11].map((seed, index) => (
          <filter key={seed} id={`rough-${"abc"[index]}`} x="-10%" y="-10%" width="120%" height="120%">
            <feTurbulence type="fractalNoise" baseFrequency="0.04" numOctaves="2" seed={seed} />
            <feDisplacementMap in="SourceGraphic" scale="2.4" />
          </filter>
        ))}
      </defs>
    </svg>
  );
}

function ShapePaths({ shape, fill = "var(--figure-fill, transparent)", width }: { shape: Shape; fill?: string; width: number }) {
  return (
    <>
      {shape.fill?.map((d) => (
        <path key={d} className="shape-fill" d={d} fill={fill} stroke="currentColor" strokeWidth={width} strokeLinejoin="round" />
      ))}
      {shape.ink?.map((d) => (
        <path key={d} className="shape-ink" d={d} fill="currentColor" stroke="currentColor" strokeWidth={width} strokeLinejoin="round" />
      ))}
      {shape.stroke?.map((d) => (
        <path key={d} className="shape-stroke" d={d} fill="none" stroke="currentColor" strokeWidth={width} strokeLinecap="round" strokeLinejoin="round" />
      ))}
    </>
  );
}

export type PersonProps = {
  hat?: Hat;
  accessory?: Accessory;
  pose?: Pose;
  tint?: Tint;
  size?: number;
  run?: boolean;
  shadow?: boolean;
  delay?: number;
  flip?: boolean;
  className?: string;
  style?: CSSProperties;
  label?: string;
};

function pickVariant({
  hat,
  accessory,
  pose,
  tint,
  run,
}: {
  hat: Hat;
  accessory: Accessory;
  pose: Pose;
  tint: Tint;
  run?: boolean;
}): PixelVariant {
  if (hat === "top") return "penguin";
  if (hat === "bow") return "bunny";
  if (hat === "bucket") return accessory === "bag" ? "frog" : "bunny";
  if (hat === "beanie") return pose === "wave" ? "bunny" : "bear";
  if (hat === "cap") {
    if (accessory === "crate") return tint === "accent" ? "duck" : "fox";
    return "cat";
  }
  if (accessory === "ladder") return "frog";
  if (accessory === "crate") return "fox";
  if (tint === "smudge") return "frog";
  if (run) return "duck";
  return "cat";
}

/** One pixel critter. Decorative unless `label` is given. */
export function Person({
  hat = "none",
  accessory = "none",
  pose = "idle",
  tint = "paper",
  size = 40,
  run,
  shadow = true,
  delay = 0,
  flip,
  className = "",
  style,
  label,
}: PersonProps) {
  const variant = pickVariant({ hat, accessory, pose, tint, run });
  return (
    <span
      className={`figure-person pixel-person ${run ? "is-pixel-run" : ""} ${className}`.trim()}
      style={{ width: size, height: size * 1.05, ...style }}
      role={label ? "img" : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
      data-look="true"
      data-variant={variant}
    >
      {shadow && <span className="figure-shadow" />}
      <PixelMascot
        variant={variant}
        size={size}
        pose={pose}
        run={run}
        flip={flip}
        delay={delay}
        tint={tint}
        hat={variant === "bunny" ? "none" : hat}
        accessory={accessory}
      />
    </span>
  );
}

/** One hand-drawn object: a Markdown file, a terminal window, a package box. */
export function Doodle({
  kind,
  size = 64,
  className = "",
  label,
}: {
  kind: DoodleKind;
  size?: number;
  className?: string;
  label?: string;
}) {
  const fill = "var(--figure-fill, transparent)";
  return (
    <svg
      viewBox="-54 -54 108 108"
      width={size}
      height={size}
      className={`figure-doodle ${className}`}
      role={label ? "img" : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
    >
      <ShapePaths shape={OBJECTS[kind]} fill={fill} width={3.2} />
    </svg>
  );
}

/** A speech bubble with a little tail. */
export function Bubble({
  children,
  className = "",
  tail = "left",
}: {
  children: ReactNode;
  className?: string;
  tail?: "left" | "center" | "right";
}) {
  return (
    <span className={`figure-bubble ${className}`}>
      {children}
      <span aria-hidden="true" className={`figure-bubble-tail tail-${tail}`} />
    </span>
  );
}

/** A small group of different figures. */
export function Crew({ className = "" }: { className?: string }) {
  return (
    <span className={`figure-crew ${className}`} aria-hidden="true">
      <Person hat="bucket" tint="accent" pose="wave" size={26} delay={0.2} />
      <Person hat="none" tint="smudge" pose="idle" size={22} delay={0.5} />
      <Person hat="cap" tint="paper" pose="cheer" size={26} delay={0.8} />
    </span>
  );
}
