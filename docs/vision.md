# Vision

> SUNDER exists to make software composition an explicit security boundary rather than an implicit act of trust.

An application owner can deny an extension a database handle and still let it update records through a dependency. Reviewing each component's grants in isolation misses this relationship. Reviewing only its imports misses the host's decision about which implementation satisfies them.

SUNDER's design starts with a composition that names the participants, typed connections and direct grants. An inspector can derive possible routes to resources from those decisions. An embedding can apply the same decisions at linking and at each protected operation. In the prototype, a developer can change one edge and see both the report and the executable behavior change.

The v0.3 workflow lets a developer review a proposed composition change as a change in reachable authority, identify the reviewed artifacts and enforce that selection on the next run. A narrow service can reduce the operations available through a route. Describing that restriction accurately, especially for unfamiliar dependencies, is an open analysis problem. Existing runtimes already offer typed composition and capabilities. The test for SUNDER is whether explaining and verifying composition changes improves decisions developers make.
