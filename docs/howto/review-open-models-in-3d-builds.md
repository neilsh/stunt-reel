---
summary: "Put open models into a Claude 3D Builds artifact to spin, measure and comment on them."
---

# Review open models in 3D Builds

[Claude 3D Builds](https://support.claude.com/en/articles/19151300-get-started-with-claude-3d-builds) shows a model you can spin, measure and comment on.
The export holds only this repository's open models, never game shapes.

1. Export the props, on the branch that holds the rows under review:

   ```sh
   mise run cad-export -- --ids 0x0351,0x0353 --out build/scratch/cad-export/harbour
   ```

   Several ids stand side by side in the order given.
   Weapon models, such as tanks, guns, missiles and warships, are refused.
2. In a Claude session, ask it to create a 3D Builds artifact and publish that folder's `project/` files into it.
3. Open the artifact, then spin, measure, or select a spot and comment.

What you see:

- Models are full size: 1,000 mm reads as 1 m.
- Each prop has one part for each colour.
  In a trial on 2026-12-21, 3D Builds gave an imported mesh one colour.
  Past 24 colours in a model, near ones merge.
- Colours are the model's true colours where it has them, else the island palette's.
- Faces of one colour that do not close a solid are thickened into a thin plate, so a plate part's volume means nothing.
  Weights mean nothing either: every part has a placeholder density.
- Lines, discs and lamps are left out, so a thin leg or a wire can be missing.
- The viewer may note that a mesh was patched or folded; check that spot against `mise run prop-sheet -- --ids 0x0351` before judging the model by it.
