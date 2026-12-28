//!
//! vim-cmd parser.
//!

use crate::VI;
use crate::parser::common::{parse_motion, parse_motion_or_textobject, parse_multiplier};
use crate::parser::core::{peek, token};
use crate::parser::{ParseResult, ctrl};
use crate::vim_data::{Mark, Motion, PasteOpt, PastePos, Register, Scrolling, Vim, VisualSelect};

#[inline]
pub fn parse_normal(mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    match peek!(cmd) {
        ('0', _) => return Vim::Move(1, Motion::StartOfLine).completed(),
        _ => {}
    }

    let (mul, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    parse_mark(cmd)
        .or_else(|| parse_visual(cmd))
        .or_else(|| parse_motion(mul, cmd, vi))
        .or_else(|| parse_scroll(mul, cmd))
        .or_else(|| parse_replace(mul, cmd))
        .or_else(|| parse_change(mul, cmd, vi))
        .or_else(|| parse_delete(mul, cmd, vi))
        .or_else(|| parse_yank(mul, cmd, vi))
        .or_else(|| parse_other_edits(mul, cmd))
}

#[inline]
fn parse_other_edits(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'a' => Vim::Append(mul.unwrap_or(1)).completed(),
        'o' => Vim::AppendLine(mul.unwrap_or(1)).completed(),
        'C' => Vim::Change(mul.unwrap_or(1), Motion::EndOfLine).completed(),
        's' => Vim::Change(mul.unwrap_or(1), Motion::Right).completed(),
        'S' => Vim::Change(mul.unwrap_or(1), Motion::EndOfLine).completed(),
        '<' => Vim::Dedent(mul.unwrap_or(1)).completed(),
        'D' => Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::EndOfLine).completed(),
        'x' => Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::Right).completed(),
        'X' => Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::Left).completed(),
        '>' => Vim::Indent(mul.unwrap_or(1)).completed(),
        'i' => Vim::Insert(mul.unwrap_or(1)).completed(),
        'J' => Vim::JoinLines(mul.unwrap_or(1)).completed(),
        'O' => Vim::PrependLine(mul.unwrap_or(1)).completed(),
        ctrl::R => Vim::Redo(mul.unwrap_or(1)).completed(),
        '.' => Vim::Repeat(mul.unwrap_or(1)).completed(),
        'u' => Vim::Undo(mul.unwrap_or(1)).completed(),
        _ => ParseResult::Continue,
    }
}

#[inline]
fn parse_yank(mul: Option<u32>, mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    let (register, register_token) = match peek!(cmd) {
        ('"', rest) => {
            cmd = rest;
            (
                match token!(cmd) {
                    tok @ 'a'..='z' => Register::Named(tok),
                    tok @ 'A'..='Z' => Register::Append(tok.to_ascii_lowercase()),
                    tok @ '0'..='9' => Register::Numbered(tok as u8 - b'0'),
                    '_' => Register::Sink,
                    '*' | '+' => Register::Clipboard,
                    '/' => Register::Match,
                    '.' => Register::Insert,
                    '%' => Register::File,
                    ':' => Register::Cmd,
                    _ => return ParseResult::Invalid,
                },
                true,
            )
        }
        _ => (Register::Default, false),
    };

    match token!(cmd) {
        'y' => {
            let (mul2, rest) = parse_multiplier(cmd, vi);
            cmd = rest;

            match parse_motion_or_textobject(mul2, cmd, vi) {
                ParseResult::Break(Vim::Move(mul2, motion), c) => {
                    return Vim::Yank(mul.unwrap_or(1) * mul2, register, motion).completed_with(c);
                }
                ParseResult::Break(..) | ParseResult::Invalid => return ParseResult::Invalid,
                ParseResult::Incomplete => return ParseResult::Incomplete,
                ParseResult::Continue => {}
            }

            if token!(cmd) == 'y' {
                Vim::Yank(mul.unwrap_or(1), register, Motion::FullLine).completed()
            } else {
                ParseResult::Invalid
            }
        }
        'Y' => Vim::Yank(mul.unwrap_or(1), register, Motion::FullLine).completed(),
        'p' => Vim::Paste(
            mul.unwrap_or(1),
            register,
            PastePos::AfterChar,
            PasteOpt::None,
        )
        .completed(),
        'P' => Vim::Paste(
            mul.unwrap_or(1),
            register,
            PastePos::BeforeChar,
            PasteOpt::None,
        )
        .completed(),
        ']' | '[' => match token!(cmd) {
            'p' => Vim::Paste(
                mul.unwrap_or(1),
                register,
                PastePos::AfterChar,
                PasteOpt::Indent,
            )
            .completed(),
            'P' => Vim::Paste(
                mul.unwrap_or(1),
                register,
                PastePos::BeforeChar,
                PasteOpt::Indent,
            )
            .completed(),
            _ => ParseResult::Invalid,
        },
        'g' => match token!(cmd) {
            'p' => Vim::Paste(
                mul.unwrap_or(1),
                register,
                PastePos::AfterChar,
                PasteOpt::CursorAtEnd,
            )
            .completed(),
            'P' => Vim::Paste(
                mul.unwrap_or(1),
                register,
                PastePos::BeforeChar,
                PasteOpt::CursorAtEnd,
            )
            .completed(),
            _ => ParseResult::Invalid,
        },
        _ => {
            if register_token {
                ParseResult::Invalid
            } else {
                ParseResult::Continue
            }
        }
    }
}

#[inline]
fn parse_replace(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    if token!(cmd) != 'r' {
        return ParseResult::Continue;
    }

    let tok = token!(cmd);
    Vim::Replace(mul.unwrap_or(1), tok).completed()
}

#[inline]
fn parse_change(mul: Option<u32>, mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    if token!(cmd) != 'c' {
        return ParseResult::Continue;
    }

    let (mul2, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    match parse_motion_or_textobject(mul2, cmd, vi) {
        ParseResult::Break(Vim::Move(mul2, motion), c) => {
            return Vim::Change(mul.unwrap_or(1) * mul2, motion).completed_with(c);
        }
        ParseResult::Break(..) | ParseResult::Invalid => return ParseResult::Invalid,
        ParseResult::Incomplete => return ParseResult::Incomplete,
        ParseResult::Continue => {}
    }

    if token!(cmd) == 'c' {
        Vim::Change(mul.unwrap_or(1), Motion::FullLine).completed()
    } else {
        ParseResult::Invalid
    }
}

#[inline]
fn parse_delete(mul: Option<u32>, mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    if token!(cmd) != 'd' {
        return ParseResult::Continue;
    }

    let (mul2, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    match parse_motion_or_textobject(mul2, cmd, vi) {
        ParseResult::Break(Vim::Move(mul2, motion), c) => {
            return Vim::Delete(mul.unwrap_or(1) * mul2, Register::Default, motion)
                .completed_with(c);
        }
        ParseResult::Break(..) | ParseResult::Invalid => return ParseResult::Invalid,
        ParseResult::Incomplete => return ParseResult::Incomplete,
        ParseResult::Continue => {}
    }

    if token!(cmd) == 'd' {
        Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::FullLine).completed()
    } else {
        ParseResult::Invalid
    }
}

#[inline]
fn parse_scroll(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'z' => match token!(cmd) {
            'z' => Vim::Scroll(1, Scrolling::MiddleOfScreen).completed(),
            't' => Vim::Scroll(1, Scrolling::TopOfScreen).completed(),
            'b' => Vim::Scroll(1, Scrolling::BottomOfScreen).completed(),
            _ => ParseResult::Invalid,
        },
        ctrl::Y => Vim::Scroll(mul.unwrap_or(1), Scrolling::Up).completed(),
        ctrl::E => Vim::Scroll(mul.unwrap_or(1), Scrolling::Down).completed(),
        ctrl::B => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageUp).completed(),
        ctrl::F => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageDown).completed(),
        _ => ParseResult::Continue,
    }
}

#[inline]
fn parse_visual(mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'v' => Vim::Visual(VisualSelect::Chars).completed(),
        'V' => Vim::Visual(VisualSelect::Lines).completed(),
        ctrl::V => Vim::Visual(VisualSelect::Block).completed(),
        _ => ParseResult::Continue,
    }
}

#[inline]
fn parse_mark(mut cmd: &str) -> ParseResult<Vim> {
    if token!(cmd) != 'm' {
        return ParseResult::Continue;
    };

    match token!(cmd) {
        tok @ 'a'..'z' => Vim::Mark(Mark::Char(tok)).completed(),
        '\'' | '`' => Vim::Mark(Mark::Jump).completed(),
        '[' => Vim::Mark(Mark::ChangeStart).completed(),
        ']' => Vim::Mark(Mark::ChangeEnd).completed(),
        '<' => Vim::Mark(Mark::VisualAnchor).completed(),
        '>' => Vim::Mark(Mark::VisualLead).completed(),
        '^' => Vim::Mark(Mark::Insert).completed(),
        _ => ParseResult::Invalid,
    }
}
