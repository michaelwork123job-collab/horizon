# RustCraft Classic Preview — experimental

This is not a complete port of Minecraft 1.8.1. It tests the actual legacy section storage
and classic four-layer Superflat generator in Horizon's existing native game loop and renderer.
The game still uses 26.3 gameplay, registries, UI, prepared resources, and modern save format.
It must never open or overwrite a genuine 1.8.1 world. Its saves are separate.

Extract the preview package to a new folder. Use JOGAR-CLASSIC-PREVIEW.cmd to locate the
previously prepared 26.3 resources. If automatic detection fails, select the resources folder
that contains horizon-resources.json. The preview creates its own game directory under
%LOCALAPPDATA%/RustCraft/classic-preview. This is a single-player development test, no account.
Do not replace the normal RustCraft/Horizon executable.
The original Minecraft files are not distributed.
