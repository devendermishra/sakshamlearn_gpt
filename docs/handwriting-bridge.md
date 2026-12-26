# Handwriting bridge

Rust feature components own saved ink, exercise identity, calibration, and save/retry feedback. `src/writing.rs` passes configuration to the bundled `trace.js`, `trace_guide.js`, and `ink.js` through Dioxus evaluation and receives edits/results. `pencil.js` renders worksheet/pencil work. Keep message fields and event meanings compatible.

Shared physical paper constants, calibration corrections, and legacy alphabet-row conversion live in `saksham-core::handwriting`; UI code imports these models directly. `Ink` remains nested cells/strokes/points. Preserve normalized coordinates, calibrated physical guide spacing, English legacy-row alignment, continuous rough-work conversion, and separate answer/rough-work keys. Guide/model rendering and saved ink must keep their existing relationship.

Canvas listeners belong to their mounted surface. Navigation and Android pause must flush interrupted/dirty strokes; resume and remount must not duplicate listeners or timers. Preserve pen/palm discrimination, coalesced-event fallback, bounded backing dimensions, and batching/checkpoint behavior.

Rust's presentation layer may evaluate JavaScript and translate messages into application inputs. Core rules must not invoke the DOM, Dioxus evaluation, or Android APIs. Update the relevant canvas unit and Windows UI checks when a bridge or coordinate contract changes. Device stylus and palm acceptance still requires the two physical tablets.
