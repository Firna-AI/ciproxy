# @ciproxy/site

The private ciproxy marketing and documentation site at `ciproxy.dev`.
One Astro project serves the marketing pages and Starlight at `/docs/`.
The site has no open licence.

The pages follow the marketing and docs mockups under
[docs/mockups](../../docs/mockups/README.md):

- `/` is the landing page: the hero with a picture of the product, how it
  works, the features, the cost claim, the pricing teaser, security, and the
  closing call to action.
- `/pricing/` has the tiers, the add-ons, the feature comparison, and the
  questions. The last question shows the calculation of the cost claim.
- `/terms/` and `/privacy/` are the approved terms of service and privacy
  policy of Firna Ltd, the provider of ciproxy. The privacy policy also
  shows the decided data retention.
- `/docs/` is Starlight with a Graphite theme. Its sidebar groups the pages:
  - Start here: Overview at `/docs/`, Quickstart, and How ciproxy works.
    Under its intro, How ciproxy works shows a picture of the parts of
    ciproxy and the path of one job.
  - Guides under `/docs/guides/`: Add a machine, Connect an overflow
    provider, Move your workflows, Set a spend limit, and Remove a machine.
  - Reference under `/docs/reference/`: Labels and VM sizes, The macOS
    image, Agent install options, GitHub App permissions, and Plans and
    starts.
  - Security under `/docs/security/`: Job isolation, and The agent
    connection.

The look is Graphite:

- One top bar serves both parts. The marketing pages show the wordmark on
  the left, and Pricing, Docs, GitHub, Sign in, and Start free on the right.
  On a phone, a menu holds the links. The docs show the wordmark with "Docs",
  the Starlight search, Pricing, GitHub, and the same actions. A narrow docs
  window hides Pricing, GitHub, and Sign in.
- The GitHub link is text, with no icon. It opens the public repository of
  ciproxy, `https://github.com/Firna-AI/ciproxy`.
- Every marketing page ends with the footer.
- The docs use a Graphite theme of Starlight. Black is the one accent, and
  Geist and Geist Mono are the faces. Code is in the ink, because colour
  marks status only.
- The site is light only and has no theme switch. It stays light when the
  system or a stored choice asks for dark, and also without JavaScript.
- An aside (`:::note`, `:::tip`, `:::caution`, `:::danger`) is a box with a
  full hairline border, never a left accent edge. A note or a tip is white,
  a caution is amber, and a danger is rose. No other box has a left accent
  edge either.
- The Starlight search override uses the Pagefind index. It groups matches
  by page and counts the heading results that it shows. Up and Down select
  a result, and Enter opens it. Tab, click, and middle click use normal
  links. Clear empties the query. Escape and Cancel close the dialog.
  Dismissal returns focus to the search button. Opening a heading on the
  current page continues keyboard navigation at that heading.
  The input keeps focus during arrow selection and announces the active
  heading to screen readers. Search needs JavaScript and a production
  build, which generates the Pagefind index.

Rules for work on the site:

- Take every colour, font, and radius from the `--c-*`, `--r-*`, and
  `--font-*` custom properties of the [token package](../tokens/README.md).
  A small data mark, such as a slot segment or the end of a bar, takes its
  corner from `--r-mark-*`.
- Take every price, limit, and tier feature from `src/data/tiers.ts`. A
  feature that ships after the launch says "Coming later".
- The cost claim computes every number from the dated list prices in
  `src/data/price-lists.ts`. Check those prices and their date each month.
- Every button that opens sign-in says "Start free". It and the "Sign in"
  link open the dashboard at `https://app.ciproxy.dev/sign-in`.
- Add a link only when its page exists. A marketing page links to a docs
  page through `docsLinks`, which shows the link only once the page exists.
  The GitHub mark of the footer mockup is not on the site yet.
- The picture of the product in the hero is a static illustration with
  fixed values, and its caption says so. The site shows no customer logos,
  quotes, or press.
- Icons are the Lucide paths in `src/components/icon/icons.ts`, under the
  licence beside them. The site adds no icon package.

Rules for the docs pages:

- A docs page states only what the [protocol docs](../../docs/protocol/)
  require and the product does. The dashboard steps use the names of the
  protocol docs, such as **Machines**, **Add machine**, and **Settings**
  under **Overflow**.
- The Markdown check of the gate refuses HTML and component tags, such as
  `<Steps>` or `<LinkCard>`, in the source of a docs page. An MDX page shows
  a component without a tag, in one of two ways:
  - It maps a Markdown element to a component with
    `export const components`. The Quickstart maps its ordered list to
    `StepsList`, which puts the list in Starlight `Steps`.
  - It calls `jsx()` of `astro/jsx-runtime` in an expression, such as
    `{jsx(Badge, { text: "Default" })}`. The Overview and the Quickstart
    draw their link cards with `CardGrid` and `LinkCard` in this way.
    How ciproxy works shows its picture with `{jsx(JobPathFigure)}`.
- Keep the data of such a call in an `export const` block, and the call on
  one line. Prettier formats the block as JavaScript, but it formats an
  expression on several lines as Markdown text and drops its indent.
- A page that shows a value of `src/data/` is MDX. It imports the value and
  writes it as an expression, such as `{freePlanNote}`. Prices, limits, and
  tier features come from `src/data/tiers.ts`. The VM disk of a default job
  and the image budget come from `src/data/hardware.ts`, because they change
  with the image.
- A code example that shows a change, but copies the code after it, uses
  `CodeBlock` through `jsx()`, with its distinct `copy` text. The Quickstart
  and Move your workflows show the runs-on change with `runsOnJob` of
  `src/data/workflow.ts`, and Copy gives the whole job after the change.
  `CodeBlock` carries `not-content`, so the Starlight article styles stay
  out of it.
- A link between docs pages uses its absolute address, such as
  `/docs/reference/labels/`, so that the gate does not read it as a file.
- One fact has one page, and the other pages link to it. The full example
  of a job container is under "Run steps in another image" of Move your
  workflows. The list of supported Linux distributions is under "What the
  machine needs" of Add a machine.
- The picture of How ciproxy works is a short form of the page. Its text is
  in `src/data/job-path.ts`. Its numbers are the steps of "A job on your
  machines", so change the steps and the picture together. The picture is
  real text in HTML boxes, so it reads on a phone and with a screen reader.
  It carries `data-pagefind-ignore`, so that search shows the text of the
  page and not this copy.

Rules for the legal pages:

- The sections of the terms and their text come from
  `src/data/legal-terms.ts`. Those of the privacy policy come from
  `src/data/legal-privacy.ts`. `src/data/legal.ts` joins them into the two
  pages. Each page file, `src/pages/terms.astro` or
  `src/pages/privacy.astro`, gives the effective date of its text.
- Both texts are approved. Each change to a text is a new version, which
  needs the owner's approval. Set the effective date of its page to the
  day that the new version goes live.
- On the day that a new version of the terms goes live, an operator emails
  the billing address of each paid workspace, as
  [Announce a new version of the terms](../../deploy/operations.md#announce-a-new-version-of-the-terms)
  says.
- The terms define "the customer", which holds a workspace, and "you", the
  person who signs in. Each clause names the party that it binds.
- When a text states a legal right or tells a person how to use it, give
  each channel or detail as a help, not as a condition. Add no condition
  that the law does not set, such as where the person lives.
- Take each provider role and each transfer safeguard from the current
  data processing agreement or privacy policy of that provider. Name the
  document, its date, and its section in a comment beside the sentence.
- The data retention of the privacy policy shows its text first. The table
  of the decided limits and the job history of each plan come after it.
  The limits come from `src/data/legal.ts`.
- Each retention period of the privacy policy is a requirement in
  [Data retention](../../docs/protocol/security-data.md#data-retention).
  Change the requirement and the text together.

## Development

Use the Node version in [.nvmrc](../../.nvmrc).
Run these commands from the repository root:

```sh
npm --prefix ts ci
npm --prefix ts run site:dev -- --host 0.0.0.0
npm --prefix ts run site:typecheck
npm --prefix ts run site:lint
npm --prefix ts --workspace @ciproxy/site run test
npm --prefix ts --workspace @ciproxy/site run test:browser
npm --prefix ts run site:build
npm --prefix ts --workspace @ciproxy/site run format
```

Open `/` and `/docs/` on the URL printed by Astro.
The production build goes to `dist/`.
The typecheck uses `astro check` with the strict TypeScript configuration.
ESLint uses the Astro plugin and recommended TypeScript rules.
Prettier uses the Astro plugin.
The tests under `_tests_` run on the Node test runner. They cover the choice
of the cheapest plan, the calculation of the cost claim, search selection
and heading counts, and the Copy text of the runs-on examples of the docs.
The search tests also cover query changes during unfinished searches.
The browser tests in `_tests_/browser/docs.test.ts` use the same Node test
runner with `playwright-core`. They need Google Chrome installed. They build
and serve a fresh production site with its real search index. They check
focus after same-page result navigation and after Escape and Cancel
dismissals. They also check the place of each box of the picture of How
ciproxy works. `_tests_/browser/job-path-places.ts` finds each box of
`jobPath` by its title, and groups the boxes into rows and columns where
they overlap. Each test compares that table of parts with a literal table.
In a window of 720 px, the path is a row, with Boat under ciproxy and the
machine under the runner. In a window of 840 px, beside the sidebar, the
five boxes form one column. Two boxes in one cell, or a box that the page
does not show, also change the table.
Keep each browser test in that file, so that the suite builds the site once.
The Node test runner runs each test file in its own process at the same
time.
Run site builds and test commands one at a time. Astro shares its `.astro/`
prerender directory.
The Copy test builds the site with
`astro build` into a temporary folder and reads the Copy text of each example
from the built pages. `_tests_/built-site.ts`
holds that build and the reader of the Copy text.
The claim keeps hardware slots separate from concurrent default jobs.
It subtracts the 140 GB image budget before the host and job disk split.
Each default job reserves its VM disk: the current image with the 20 GB of
free disk of the label `ciproxy`. `src/data/hardware.ts` holds that VM disk
as one value from `RootSizing` of `ciproxy-agent`. Change the value when the
image or that rule changes. The docs page Labels and VM sizes shows it in
whole GB. The AX42 calculation combines its two 512 GB
disks into one 1,024 GB filesystem, which fits all six slots.

The build prints a Starlight warning about one code theme.
That warning is about dark mode, which the site does not use.
The build also says that no docs entry `404` exists, so Starlight uses its
own 404 page.
Astro keeps rendered pages in `node_modules/.astro`.
Delete that folder after a change to the code block settings.

The site declares the YAML version that Starlight needs for server rendering.
This keeps it separate from the Markdown lint tool's YAML version.

## Key Code

- [astro.config.mjs](astro.config.mjs) registers Starlight, its component
  overrides, the theme files, the code block look, and the sidebar.
- [src/pages/](src/pages/index.astro) holds the marketing pages: the landing
  page, the pricing page, and the two legal pages.
- [src/layouts/MarketingLayout.astro](src/layouts/MarketingLayout.astro) is
  the frame of a marketing page: the top bar, the rails, and the footer.
- [src/components/marketing/](src/components/marketing/Section.astro) holds
  the sections of the landing page, the section parts, the code block, and
  the footer.
- [src/components/pricing/](src/components/pricing/PriceCards.astro) holds
  the parts of the pricing page.
- [src/components/legal/LegalPage.astro](src/components/legal/LegalPage.astro)
  is the view of the terms and the privacy policy: the head with the
  effective date, the switch, "On this page", and the sections.
- [src/data/legal.ts](src/data/legal.ts) exports the legal pages, the
  retention rows, and the job history windows.
  [src/data/legal-terms.ts](src/data/legal-terms.ts) and
  [src/data/legal-privacy.ts](src/data/legal-privacy.ts) hold the sections
  and the text of each page.
- [src/components/site-header/SiteHeader.astro](src/components/site-header/SiteHeader.astro)
  is the top bar. Its `section` prop selects the page that it marks, and the
  docs form.
- [src/components/Brand.astro](src/components/Brand.astro) draws the wordmark.
  [src/components/BrandMark.astro](src/components/BrandMark.astro) draws the
  mark for the wordmark and the picture of How ciproxy works.
- [src/data/brand.ts](src/data/brand.ts) holds the SVG paths used by the mark
  component and [src/pages/favicon.svg.ts](src/pages/favicon.svg.ts).
  That endpoint serves `/favicon.svg` with the mark in the ink colour.
- [src/components/LinkButton.astro](src/components/LinkButton.astro) is a
  link with the look of a button, and
  [src/components/icon/Icon.astro](src/components/icon/Icon.astro) an icon.
- [src/data/](src/data/tiers.ts) holds the data of the pages: the tiers, the
  plan choice, the comparison, the price lists, the slot rule, the cost
  claim, the legal text, the addresses, the values of the illustration,
  and the text of the picture of How ciproxy works.
- [src/components/starlight/](src/components/starlight/Header.astro) holds
  the Starlight overrides: the head, the top bar with the search, the page
  title with its lead, and the light-only theme provider and theme switch.
- [src/components/starlight/Search.astro](src/components/starlight/Search.astro)
  is the docs search dialog. Its `search/` modules load the Pagefind API,
  manage queries and selection, render grouped headings, and handle focus
  and keyboard controls. The result count and rows use one collection.
- [src/styles/starlight/theme.css](src/styles/starlight/theme.css) maps the
  Starlight variables to the tokens. The other files in that folder restyle
  the frame, the columns, the article, its blocks, the asides, and the
  search.
- [src/content/docs/docs/](src/content/docs/docs/index.mdx) holds the docs
  pages: `index.mdx` is `/docs/`, and the folders `guides`, `reference`, and
  `security` hold the pages of those sidebar groups.
  Connect an overflow provider links to the Boat guide. The Boat guide
  keeps its source path for the overflow crate README. It uses the slug
  `docs/guides/boat`, and Astro redirects its old URL there.
- [src/components/docs/StepsList.astro](src/components/docs/StepsList.astro)
  shows the ordered list of a docs page as Starlight steps.
- [src/components/docs/JobPathFigure.astro](src/components/docs/JobPathFigure.astro)
  is the picture of How ciproxy works: the parts of ciproxy and the path of
  one job. `JobPathBox.astro` draws a box, and `JobPathArrow.astro` an
  arrow. The figure takes its layout from its own width: a row from 560 px,
  and a column below that.
- [src/data/docs-links.ts](src/data/docs-links.ts) names the docs pages that
  the marketing pages link to, such as the docs links of the footer.
- [src/content/i18n/en.json](src/content/i18n/en.json) changes Starlight
  labels, such as the search label.
- [src/components/Tokens.astro](src/components/Tokens.astro) adds the token
  custom properties and the fonts to a page.

The [gate](../../xtask/README.md) checks the build, types, lint, and format.
