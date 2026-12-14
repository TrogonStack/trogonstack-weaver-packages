# Safe regeneration

Weaver leaves old files behind when you remove a convention. Use
[`weaver-regenerate.sh`](weaver-regenerate.sh) to replace a dedicated generated
directory after a successful run.

The wrapper stages the new files beside the output. A failed or empty
generation leaves the previous files in place. A `.weaver-regeneration-files`
manifest records which files the wrapper owns.

## Use the wrapper

Run the wrapper from the directory where the registry and template paths in
the command resolve. Pass the output directory to the wrapper and all
`weaver registry generate` arguments after `--`. End the command with the
template target. The wrapper supplies the output directory to Weaver.

```bash
/path/to/trogonstack-weaver-packages/regeneration/weaver-regenerate.sh \
  --output internal/semconv \
  -- \
  -r registry \
  --v2 \
  -t /path/to/trogonstack-weaver-packages/templates \
  --param import_path=example.com/myservice/internal/semconv \
  code/go
```

Set `WEAVER` to select a specific Weaver executable.

```bash
WEAVER=/path/to/weaver \
  /path/to/trogonstack-weaver-packages/regeneration/weaver-regenerate.sh \
    --output internal/semconv \
    -- \
    -r registry \
    --v2 \
    -t /path/to/trogonstack-weaver-packages/templates \
    code/rust
```

Create the parent directory first. Use a path without `.`, `..` or symlinks.
The wrapper creates the output directory when it is absent.

## Existing output and unrelated files

Use a dedicated generated directory and keep handwritten source outside it.
The wrapper refuses an output path that is a symlink, has a symlink parent, or
contains symlinks. It also rejects filesystem roots, top-level directories,
`.git` paths, and the working or home directory and their parents.

When the output already exists, the wrapper reads its manifest and carries
forward files the wrapper did not generate. On later runs, files listed in the
manifest that the new generation no longer produces are removed with the old
directory. New generated files replace old generated files at the same path.

On the first run, all existing files are unowned. The wrapper preserves them
and stops if one would be overwritten. When migrating from another tool,
generate into a new directory and compare it with the old one before switching.
This also prevents old generated files from being carried forward.

Keep `.weaver-regeneration-files` with the generated output. Commit it when
the generated directory is committed, and do not edit it by hand.

## Recover from an interrupted replacement

The wrapper moves the old directory aside, then moves the new one into place.
Readers may briefly see no directory between those moves. If installation
fails, the wrapper tries to restore the previous output.

For an output named `semconv`, the sibling `.semconv.weaver-regeneration`
prevents a second run from starting. If it remains after an interruption,
confirm no run is active. Check its `previous` directory for the old output
and restore it if needed before moving the staging directory aside.
