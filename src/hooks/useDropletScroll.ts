import { useEffect, useRef, useState } from "react";
import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";

if (typeof window !== "undefined") {
  gsap.registerPlugin(ScrollTrigger);
}

interface DropletOptions {
  trigger: string | Element;
  start?: string;
  end?: string;
  stagger?: number;
  duration?: number;
}

export function useDropletScroll(options: DropletOptions) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [isReady, setIsReady] = useState(false);

  useEffect(() => {
    const ctx = gsap.context(() => {
      const elements = gsap.utils.toArray<HTMLElement>(
        containerRef.current?.querySelectorAll("[data-droplet]") || []
      );

      if (elements.length === 0) {
        setIsReady(true);
        return;
      }

      gsap.set(elements, { opacity: 0, scale: 0.3, y: 80, rotation: -5 });

      ScrollTrigger.batch(elements, {
        start: options.start || "top 90%",
        end: options.end || "bottom 20%",
        onEnter: (batch) =>
          gsap.to(batch, {
            opacity: 1,
            scale: 1,
            y: 0,
            rotation: 0,
            duration: options.duration || 0.9,
            stagger: options.stagger || 0.12,
            ease: "elastic.out(1, 0.6)",
            overwrite: true,
          }),
        onLeaveBack: (batch) =>
          gsap.to(batch, {
            opacity: 0,
            scale: 0.3,
            y: 80,
            rotation: -5,
            duration: 0.5,
            ease: "power2.in",
            overwrite: true,
          }),
      });

      setIsReady(true);
    }, containerRef);

    return () => ctx.revert();
  }, [options.start, options.end, options.stagger, options.duration]);

  return { containerRef, isReady };
}