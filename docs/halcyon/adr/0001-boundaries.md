# ADR 0001 · Propose incremental boundaries

Status proposed in Phase 00. No framework, API contract or binary split adopted.

The existing manager already starts on demand, supervises replaceable workers and holds the tray. Begin with in-process Rust interfaces around these owners. This preserves handoff, Linux paths and existing settings, avoids an extra resident broker and gives one writer for policy. It also couples controller lifetime to manager failure. Revisit if idle memory, recovery or upstream churn warrants a smaller host. Benchmark before extracting a separate application in Phase 16.

Keep renderer isolation. Loading wallpaper code into the controller would share failure and memory lifetimes. Avoid a second parallel engine or polling service. Keep UI activation separate from resume. Model pause as a reversible optimization and suspension as verified teardown. A failed teardown must surface degraded state and retain recovery controls.

Prototype overlay choices only after authorization. Compare native CPU-painted HWND with Direct2D/DirectComposition under identical text, transparency, input, DPI and animation workloads. Prefer the least expensive accessible option that meets quality and resource gates. Revisit after GPU loss and screen-reader tests. Require a separate rights and distribution review before any component extraction.
