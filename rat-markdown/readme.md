![stable](https://img.shields.io/badge/stability-β--3-850101)
[![crates.io](https://img.shields.io/crates/v/rat-markdown.svg)](https://crates.io/crates/rat-markdown)
[![Documentation](https://docs.rs/rat-markdown/badge.svg)](https://docs.rs/rat-markdown)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![License](https://img.shields.io/badge/license-APACHE-blue.svg)](https://www.apache.org/licenses/LICENSE-2.0)
![](https://tokei.rs/b1/github/thscharler/rat-salsa)

This crate is a part of [rat-salsa][refRatSalsa].

This adds an event-handler that supports Markdown editing
for a [TextArea](rat_text::text_area::TextArea).

* Alt-1..6 - Change the header
* '*', '_', '~' - Envelop selection with markup.
* Alt-C - Insert code block.
* Alt-I - Insert image link.
* Alt-L - Insert link.
* Alt-K - Insert reference link.
* Alt-F - Insert footmark.
* Enter - Inside a table this adds a new table row.
* Tab, Shift-Tab - Navigate inside a table.

[refRatSalsa]: https://docs.rs/rat-salsa/latest/rat_salsa/
