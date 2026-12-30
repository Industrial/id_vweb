# id_vweb

`vweb`: web search and fetch for agents, as an MCP server on stdio or from a
shell. It replaces Claude Code's WebSearch/WebFetch and the `fetch` and
`searxng` MCP servers on the default agent path. Output is written for an LLM
reader: short, structured, nothing repeated.

## Use

```sh
vweb search QUERY... [--limit N]                     # SearXNG hits: title, URL, one-line snippet
vweb fetch URL [--max-tokens N] [--selector CSS] [--pages N-M] [--focus Q]  # the main content as Markdown
vweb mcp                                             # both, as MCP tools `search` and `fetch`
vweb --version | --help
```

- **search** asks the SearXNG JSON API (`VWEB_SEARXNG`, default
  `http://localhost:4001`) and prints one block per hit, one hit per page
  (scheme, `www.`, fragment and trailing slash ignored).
- **fetch** does one HTTP GET (30 s, 5 redirects, 10 MB at most), extracts the
  main content readability-style ([dom_smoothie](https://crates.io/crates/dom_smoothie);
  the page's `<main>` when readability drops much of it), and converts it to
  Markdown without images, forms, scripts or text hidden from readers; links
  are resolved against the page's URL (or its `<base href>`).
  `--selector` returns only what a CSS selector matches. Text bodies (plain,
  JSON, Markdown…) come back as they are.
- **PDFs**: the text of each page under `## Page N`
  ([pdf-extract](https://crates.io/crates/pdf-extract), pure Rust);
  `--pages 3`, `2-5` or `4-` picks some. A PDF without a text layer says so.
- **APIs instead of pages**: `crates.io/crates/NAME[/VERSION]` (a JavaScript
  app) is read from the crates.io API: description, downloads, license, MSRV,
  links, features, recent versions and the README. `github.com/O/R/issues/N`
  and `/pull/N` are read from the REST API: the body and every comment (the
  HTML shows only some), and for a pull request its branches, size, reviews
  and review comments. The API is asked with a token from
  `gh auth token --user $VWEB_GH_USER` (default `Industrial`) when gh has one,
  sent to api.github.com only and never printed; without one GitHub allows
  60 requests an hour. When the API refuses, the HTML page is read instead,
  and the note says why. `--selector` always reads the HTML.
- **Redaction**: secret-looking strings (gitleaks' default rules: provider
  tokens, private keys, JWTs, a high-entropy `key = value`) become
  `[REDACTED:<rule>]`, in the body and in the Markdown, before anything is
  returned; the count is noted under the page.
- **Cache**: `$XDG_CACHE_HOME/vweb` (else `~/.cache/vweb`), private. A copy
  younger than 15 minutes answers alone; an older one is revalidated with
  `If-None-Match` / `If-Modified-Since`; if the server cannot be reached, the
  stored copy is served and marked stale.
- **Focus**: `--focus "the question"` (MCP `focus`) keeps only the blocks
  (paragraphs, lists, code, under their headings) that answer it: the
  question's words, stop words and endings dropped, score each block (a word
  in few blocks weighs more; a heading below the title counts); the page's
  lead block comes first, then the best blocks, in page order, within
  `--max-tokens` (400 by default with a focus). No model: the same question
  gives the same answer. The whole text is spilled, its path in the note.
- **Budget**: past `--max-tokens` (default 6000; 4 characters a token) the head
  is printed, cut at a line, and the whole text is written to
  `$XDG_CACHE_HOME/vweb/spill/<key>.md`, whose path is printed.

Notes come last, on one line: `[vweb: …]`. An error goes to stderr with exit 1
(an `isError` result over MCP); a bad command line exits 2.

With Nix: `nix run github:Industrial/id_vweb`. With cargo: `cargo install id_vweb`.

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

The tests need no network: the program runs on in-memory capabilities
(`src/memory.vlt`), HTTP is tested against a loopback server, and extraction
against the fixture pages in `tests/fixtures` (expected Markdown in
`tests/golden`; `VWEB_BLESS=1` rewrites it).

## License

MIT
