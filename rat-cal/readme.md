![semver](https://img.shields.io/badge/semver-☑-FFD700)
![stable](https://img.shields.io/badge/stability-stable-8A2BE2)
[![crates.io](https://img.shields.io/crates/v/rat-cal.svg)](https://crates.io/crates/rat-cal)
[![Documentation](https://docs.rs/rat-cal/badge.svg)](https://docs.rs/rat-cal)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![License](https://img.shields.io/badge/license-APACHE-blue.svg)](https://www.apache.org/licenses/LICENSE-2.0)
![](https://tokei.rs/b1/github/thscharler/rat-salsa)

This crate is a part of [rat-salsa][refRatSalsa].

# rat-cal

Calendar widgets for ratatui.

* `Month`

Widget for a single month.

* `Calendar<N>`

A calendar widget with very flexible layout.
N is the number of months it will display.

* `Calendar3`

A specialized calendar for 3 months in a row or column.

## Key navigation

crossterm is included.

## Selection

There are selection models for a single day or a range of days.

[refRatSalsa]: https://docs.rs/rat-salsa/
