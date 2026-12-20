# Origin and integration

EIDOLITH is extracted from [Vesperwake at 7c798f1](https://github.com/ShamelesAbyss/Vesperwake/commit/7c798f131700371002f8e45970d7b1af45032b74). That upstream snapshot was played on a physical Pixel 10 Pro Fold; it is provenance, not a claim that the new standalone repository has requalified that binary.

The extraction starts with fresh Git history. It preserves the upstream Apache-2.0 license and source notices. Vesperwake remains its own product, with its own assets, save locations, app identity, signing, releases, and repository. These are not moved into EIDOLITH.

Vesperwake-specific world generation, VSPR saves, and its Bell rules are compatibility code, not the contract for new games. Integrators can own their world and supply render snapshots and audio events through documented interfaces. The Android sample uses its own package and native library. It builds the optional Vesperwake compatibility ABI because the extracted JNI bridge retains its world-session entry points; generic Rust and desktop clients do not need that feature.

Future upgrades should be pinned by engine revision, compared against old save and API fixtures, and qualified on target Android hardware before integration into Vesperwake.
