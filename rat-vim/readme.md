![semver](https://img.shields.io/badge/semver-☑-FFD700)
![stable](https://img.shields.io/badge/stability-stable-8A2BE2)
[![crates.io](https://img.shields.io/crates/v/rat-vim.svg)](https://crates.io/crates/rat-vim)
[![Documentation](https://docs.rs/rat-vim/badge.svg)](https://docs.rs/rat-vim)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![License](https://img.shields.io/badge/license-APACHE-blue.svg)](https://www.apache.org/licenses/LICENSE-2.0)
![](https://tokei.rs/b1/github/thscharler/rat-salsa)

This crate is a part of [rat-salsa][refRatSalsa].

For examples see [rat-vim GitHub][refGithubVim].

* [Changes](https://github.com/thscharler/rat-salsa/blob/master/rat-vim/changes.md)

# vi-mode for TextArea

This implements VIM style editing for a
[rat_widget::textarea::TextAreaState].

It needs some extra state stored in a `VI` struct.

```rust
# use rat_vim::VI;
# use rat_widget::textarea::TextAreaState;
# use rat_widget::event::HandleEvent;

# let event = ratatui_crossterm::crossterm::event::Event::FocusGained;
# let event = & event;

let mut state = TextAreaState::default ();
let mut vi = VI::default ();

state.handle(event, & mut vi).expect("fine");
```

[refRatSalsa]: https://docs.rs/rat-salsa/latest/rat_salsa/

[refGithubVim]: https://github.com/thscharler/rat-salsa/blob/master/rat-vim/examples