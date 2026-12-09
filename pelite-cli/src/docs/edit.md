Edit a PE file

Usage:

    pelite-cli edit FILE [-o OUTPUT] [--image] [--fix-baserelocs] [--rebase N] [--fix-section-names]
    pelite-cli edit add-section FILE NAME --size N [--perms RWX|N] [--data base64:DATA|hex:DATA|PATH] [-o OUTPUT]

Without `-o` (`--output`), the command rewrites FILE. With `-o`, it writes
the edited bytes to OUTPUT and leaves FILE unchanged. Select one or more
changes:

* `--image` (alias `--raw`) sets each section's file offset to its virtual
  address and its raw size to its aligned virtual size. Use it for a memory
  image laid out by virtual address.
* `--fix-baserelocs` points the base relocation directory at the `.reloc`
  section. It requires a nonempty `.reloc` section and a directory entry.
* `--rebase N` applies base relocations using the difference between N and
  the current `ImageBase`. N accepts decimal or `0x` hexadecimal addresses.
  PE32 applies `HIGHLOW` fixups; PE32+ applies `DIR64` fixups. Both update
  `ImageBase`. Requires a valid relocation directory.
* `--fix-section-names` replaces section names with unique names inferred
  from their data directories and permissions.

When combined, the changes run in the order shown above.

`add-section` appends a section with the requested virtual
size. The decoded payload must fit within that size. The payload is padded on
disk to a file-alignment boundary, and any remaining virtual space is
zero-filled when loaded. Omit the payload to create a section with no on-disk
data. The command can grow the headers up to `0x1000` bytes when space is
available before the first section. It recalculates the PE checksum if the
original checksum was valid.

`--data` decodes values beginning with `base64:` or `hex:` and reads other
values as file paths.

`--perms` accepts combinations of `r`, `w`, and `x` and defaults to `r`.
A decimal or `0x` hexadecimal value sets the full PE `Characteristics`
field directly.

Examples:

    pelite-cli edit sample.dll --fix-section-names -o sample-edited.dll
    pelite-cli edit sample.dll --fix-section-names
    pelite-cli edit image.dll --image --fix-baserelocs
    pelite-cli edit sample.dll --rebase 0x180000000 -o rebased.dll
    pelite-cli edit add-section sample.dll .custom --size 0x1000 --perms rw --data hex:48656c6c6f -o sample-edited.dll

When to use:

Add a data section, convert a PE memory image, rebase pointers, or repair its
relocation directory or section names before analysis.
