# AiQL's fork of WordCraft

This is [WordCraft](https://github.com/storytold/wordcraft) 0.22.0 with changes made by AiQL for the documents of its
Platform. It is not the original: report problems with it here, not there. The licences are WordCraft's own (MIT or
Apache-2.0, see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`), for the changes too.

What is different:

- **Files managed by the page** (`?files=host`, `packaging/web/README.md`): inside a page that keeps the files, the
  editor offers no file, community or help-page commands of its own.
- **Fonts in the web editor**: storytold/wordcraft#8611, not yet in a release of the original.

Only the web editor is released here, by `.github/workflows/platform-release.yml`. The command line program is the
original's.
