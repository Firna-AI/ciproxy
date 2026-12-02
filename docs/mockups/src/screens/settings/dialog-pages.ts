// The pages of a dialog of the Labels tab, which the page that opens the
// dialog names in labels-pages.ts or new-labels-scenes.ts: the screen of the
// dialog over that page, the page that Cancel opens, and the page after the
// save. The control that opens the dialog links to its screen.

import type { CataloguePath } from "../../components/paths.ts";

export type DialogPages = {
  /** The screen of the dialog, over the page that opens it. */
  screen: CataloguePath;
  /** The page that Cancel opens. */
  cancel: CataloguePath;
  /** The page after the save. Without one, the save button acts in place. */
  save?: CataloguePath;
};
