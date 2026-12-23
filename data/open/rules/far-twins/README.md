# Far stand-ins that differ from what they replace

Each file lists the far ids of [`far-shapes.csv`](../../far-shapes.csv) whose open model does not match the shape they replace (#2918).
A file is named for the family the far id draws, up to the first `:` (`scenery:hedge` goes in `scenery.toml`), or `other.toml` when it draws no family; with one file per family, pull requests on different families do not conflict here.
[`tests/test_far_shapes.py`](../../../../tests/test_far_shapes.py) holds the files to exactly the mismatched ids and names the file each belongs in.

- `[waived]`: looked at and kept, with the reason.
- `[todo]`: still to fix, with the open issue that fixes it.

Keep each table sorted, one id per line.
A pull request that fixes an id removes its line, and the file when it was the last one.
