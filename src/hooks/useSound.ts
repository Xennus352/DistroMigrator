import { useRef, useLayoutEffect, useCallback } from "react";

export function useSound() {
  const audioRef = useRef<HTMLAudioElement | null>(null);
  const lastPlayed = useRef(-Infinity);

  useLayoutEffect(() => {
    const audio = new Audio("/atio.mp3");
    audio.volume = 0.5;
    audio.preload = "auto";
    audioRef.current = audio;
    return () => { audio.pause(); audioRef.current = null; };
  }, []);

  const play = useCallback(() => {
    const audio = audioRef.current;
    const now = performance.now();
    if (!audio || now - lastPlayed.current < 1500) return;
    lastPlayed.current = now;
    audio.currentTime = 0;
    // A blocked autoplay is discarded, never replayed on a later click.
    void audio.play().catch(() => {});
  }, []);

  return { play };
}
