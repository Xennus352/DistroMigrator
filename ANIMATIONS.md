# Animations in DistroMigrator

Every animation stays. Loops run only while the block is in view, and the app
pauses all motion when the tab is hidden or the window loses focus.

## Motion levels

- `full` — normal loops.
- `calm` — fewer loops: only the characters and brand marks move, slower and smaller.
- `off` — all animation stopped.
- `prefers-reduced-motion` — all animation stopped.
- `data-app-hidden` — every animation paused (tab hidden, window blurred).

## State phases

Views and figures carry `data-phase`:

| Phase | Meaning | Example |
|---|---|---|
| `idle` | nothing is running | empty scan page |
| `busy` | a task is running | scanning, exporting, importing, installing |
| `done` | the task finished | scan ready, backup saved |
| `error` | the task failed | update error, scan error |

A phase changes the speed or amplitude of a loop. It never removes the loop.
`data-complete="true"` marks a block whose completion one-shots just played.

Completion feedback outranks the idle motion budget. It runs in full and
calm, and stops in `off`, reduced motion and a hidden window. One-shots are
timer-backed (`useKeyedOneShot`), so each task completion plays once.

Phase checks: the scan radar keeps one loop and changes only its duration —
12 s idle, 4 s busy, 12 s done. Other phase rules change amplitude or accent,
never the animation name.

## Shell loops

1. Brand mark breathe, 5.6 s.
2. Brand mark 3D turn, 12 s.
3. Sidebar brand sway, 7.4 s.
4. Host card drift, 8.5 s.
5. Sidebar nav buttons bob, 6.8 s, four delays.
6. Nav update dot pulse, 1.8 s.
7. Status bar dot pulse, 2.4 s.
8. Busy dot pulse, 1.4 s.
9. Top bar status dot pulse, 2.1 s.
10. Top bar title slide, 7.6 s.
11. Theme switch scale, 5.4 s.
12. Icon button sway, 5.8 s.
13. Rescan icon spin, 1.1 s.
14. Status bar items bob, 6.2 s, three delays.
15. Status bar mono text pulse, 6.6 s.
16. Sidebar hanger swing, 5.6 s.
17. Cursor trail pulse, 2.2 s.
18. Cursor helper idle breathe, 4.4 s.
19. Mascot runner crosses the bottom, 9.5 s.
20. Mascot walk cycle: legs, arms, torso, two bobs, shadow.
21. Mascot peeker, 7 s.
22. Dashed doodle sway, 4 s.
23. Island icon sway, breathe and 3D turn.
24. Island title float, 6 s.
25. Island figure bob, 4.2 s.
26. Splash logo breathe, 5.6 s.
27. Splash figures bob, 6.4 s, three delays.
28. Section kickers pulse, 6.4 s, three places.

## Overview loops

29. System hero depth, 6 s.
30. System emblem sway, 7.5 s.
31. Manager rows slide, 8 s.
32. Manager dots pulse.
33. Live dots pulse.
34. Live badge pulse, 4.8 s.
35. Stat cards 3D turntable, 7.4 s, four delays.
36. Stat numbers scale, 6.2 s.
37. Stat icons sway, 6.5 s.
38. Stat meters breathe, 5.4 s.
39. Proof cards float, 8.2 s, three delays.
40. Page heading float, 9 s.
41. Toolchain heading float, 7.8 s.
42. Package bars float, 9.4 s.
43. Primary button scale, 6.4 s.
44. Pulse dots, 2.8 s.
45. Empty inline slide, 6.8 s.
46. Empty scan icon spin, 14 s.
47. Figure sway, 7.8 s.
48. Figure doodles bob, 6.6 s.
49. Figure bubbles float, 7.2 s.
50. Empty figures bob, 5.8 s, three delays.
51. Heading doodles bob, three delays.
52. Heading arrow slide.

## Scan loops

53. Scan action icons sway.
54. Scan action icons inner breathe.
55. Scan blocks bob, second delayed.
56. Scan buttons slide.
57. Format card float.
58. Search icon tilt.
59. Table-more pulse.
60. Results heading icon sway.
61. Discovered count pulse.
62. Radar sweep: 12 s idle, 4 s busy, 12 s done.
63. Radar rings spin, 80 s.
64. Radar blips pulse, three delays.
65. Package bars breathe, 4.5 s.
66. Ghost bars pulse, 3.4 s, three delays.
67. Scan loading orbit spin, 0.8 s.

## Restore loops

68. Pipeline breathe, 8 s.
69. Pipeline stages bob, three delays.
70. File sheet float.
71. Terminal sheet float.
72. Flow arrow slide.
73. Import copy float.
74. Config note slide.
75. Summary cards bob, four delays.
76. Restore groups bob, three delays.
77. Group headings slide.
78. Custom checks breathe, three delays.
79. Manager name tilt.
80. Preview heading bob.
81. Restore hint slide.
82. Command line slide.
83. Command note pulse, 5.6 s.
84. Command heading bob.

## Settings, island, splash loops

85. Version pill sway.
86. Update mark sway.
87. Update icon bob.
88. Update bar scale.
89. Info icons sway, two places.
90. Manager status pulse.
91. Update percent pulse.
92. Settings headings float.
93. Requirement skeleton pulse, 1.6 s.
94. Splash exit fade, 360 ms.
95. Theme veil wipe, 420 ms.

## SVG motion

96. Flow LED pulse.
97. Flow nodes bob, three delays.
98. Dashed flow arrows.
99. Dashed pipeline arrows.

## One-shot motion

100. Page wipe, 520 ms, two panels.
101. Island drop, 180 ms.
102. Toast entrance (legacy path).
103. Theme veil timers, 180 ms and 440 ms.
104. Progress sheen, island / update / splash.
105. View exit, GSAP, 280 ms.
106. View entrance, GSAP, 620 ms, plus block stagger.
107. View entrance CSS (overridden).
108. List stagger, 300 ms, 8–20 ms gap.
109. Click sparks, pooled, 560–980 ms.
110. Cursor hop, 420 ms.
111. Indeterminate update bar, 1.2 s.

## Pointer runtime

112. Card tilt, up to 7°.
113. Magnetic pull, up to 14 px.
114. Figure eye and head follow.
115. Cursor follow, 0.16 lerp.
116. Row hover paint.
117. Button, card and chip lift.

## Completion motion (new)

1. `check-draw` — check strokes in.
2. `ring-pop` — ring behind a done mark.
3. `badge-pop` — version or update badge.
4. `count-up` — numbers roll to the final value.
5. `row-settle` — rows land once.
6. `stage-fill` — pipeline stages fill in order.
7. `progress-finish` — bar settles, one final sheen, then the normal loop.
8. `error-shake` — shake at the failed control only.
9. `flight-to-disk` — export sheet flies to the disk doodle.
10. `done-glow` — one glow on a finished group.
11. `stamp-in` — "complete" or "validated" stamp lands.
12. `tally-bump` — summary totals bump once.
13. `group-done` — manager group shows a check.
14. `button-done` — button label changes, then relaxes.
15. `island-cheer` — island rings and cheers once.
16. `spark-at-source` — pooled burst at the button that started the task.
17. `retry-pulse` — error invites a retry.
18. `selection-settle` — checkbox snaps once.
19. `focus-ring` — one pulse on the export and install buttons.
20. Completion stamp (`completedAt` / one-shot token) so each plays once.

## Optimization rules

- Loops move `transform`-free properties: `translate`, `rotate`, `scale`,
  `opacity`. The hover and tilt `transform` stays free.
- `@property` types `--amb-amp`, `--amb-dur`, `--amb-scale`, `--amb-ry`.
- `contain: layout paint style` on animated cards, figures and lists.
- `content-visibility: auto` on long lists and below-fold stacks.
- No `will-change` on loops. One-shots clear it.
- Figure rects are cached and refreshed at most every 250 ms.
- Spark and ring nodes are pooled; no new DOM per click.
- Scroll-driven `animation-timeline: view()` settles below-fold wrappers when
  supported. The class gate stays as fallback.
- Individual `translate` / `rotate` / `scale` keep idle loops and hover nudges
  separate, so a hover never needs a second wrapper element.
- `linear()` and `@starting-style` replace JS entrance work where possible.
- `VITE_DM_PROBE=1` records frame time and running-animation count.
- Completion feedback uses `!important` priority so the idle budget cannot
  suppress it; `off`, hidden window and reduced motion still stop it.
