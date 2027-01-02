//!
//! vim-cmd parser.
//!

use crate::VI;
use crate::parser::common::{
    parse_motion, parse_motion_or_textobject, parse_multiplier, parse_register,
};
use crate::parser::core::{peekf, tokenf};
use crate::parser::{Completeness, ParseResult, ctrl};
use crate::vim_data::{
    History, Mark, Motion, PasteOpt, PastePos, Register, Scrolling, Vim, VisualSelect,
};
use log::debug;

#[inline]
pub fn parse_normal(
    mut cmd: &str,
    vi: &mut VI,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let cmd = &mut cmd;

    match peekf(cmd)? {
        ('0', _) => return Vim::Move(1, Motion::StartOfLine).completed(),
        _ => {}
    }
    let r = if let Some(r) = parse_mark(cmd)? {
        debug!("mark {:?}", r);
        Ok(Some(r))
    } else if let Some(r) = parse_visual(cmd)? {
        Ok(Some(r))
    } else if let Some(r) = parse_motion(cmd, vi)? {
        Ok(Some(r))
    } else if let Some(r) = parse_scroll(cmd, vi)? {
        Ok(Some(r))
    } else if let Some(r) = parse_replace(cmd, vi)? {
        Ok(Some(r))
    } else if let Some(r) = parse_change(cmd, vi)? {
        Ok(Some(r))
    } else if let Some(r) = parse_delete(cmd, vi)? {
        Ok(Some(r))
    } else if let Some(r) = parse_yank(cmd, vi)? {
        Ok(Some(r))
    } else if let Some(r) = parse_other_edits(cmd, vi)? {
        Ok(Some(r))
    } else if let Some(r) = parse_jump(cmd, vi)? {
        Ok(Some(r))
    } else {
        Ok(None)
    };
    r
}

#[inline]
fn parse_jump(cmd: &mut &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let mul = parse_multiplier(cmd, vi);

    let (tok, _rest) = peekf(cmd)?;
    match tok {
        ctrl::O => Vim::History(mul.unwrap_or(1), History::PrevJump).completed(),
        ctrl::I => Vim::History(mul.unwrap_or(1), History::NextJump).completed(),
        _ => Ok(None),
    }
}

#[inline]
fn parse_other_edits(
    cmd: &mut &str,
    vi: &mut VI,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let mul = parse_multiplier(cmd, vi);

    let (tok, _rest) = peekf(cmd)?;
    match tok {
        'a' => Vim::Append(mul.unwrap_or(1)).completed(),
        'o' => Vim::AppendLine(mul.unwrap_or(1)).completed(),
        '<' => Vim::Dedent(mul.unwrap_or(1)).completed(),
        '>' => Vim::Indent(mul.unwrap_or(1)).completed(),
        'i' => Vim::Insert(mul.unwrap_or(1)).completed(),
        'J' => Vim::JoinLines(mul.unwrap_or(1)).completed(),
        'O' => Vim::PrependLine(mul.unwrap_or(1)).completed(),
        ctrl::R => Vim::Redo(mul.unwrap_or(1)).completed(),
        '.' => Vim::Repeat(mul.unwrap_or(1)).completed(),
        'u' => Vim::Undo(mul.unwrap_or(1)).completed(),
        _ => Ok(None),
    }
}

#[inline]
fn parse_yank(cmd: &mut &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let register = parse_register(cmd)?;
    let mul = parse_multiplier(cmd, vi);

    let (tok, rest) = peekf(cmd)?;
    match tok {
        'y' => {
            *cmd = rest;
            match parse_motion_or_textobject(cmd, vi)? {
                Some((Vim::Move(mul2, motion), c)) => {
                    return Vim::Yank(mul.unwrap_or(1) * mul2, register, motion).completed_with(c);
                }
                Some(..) => Err(ParseResult::Invalid)?,
                None => {}
            }
            if tokenf(cmd)? == 'y' {
                Vim::Yank(mul.unwrap_or(1), register, Motion::FullLine).completed()
            } else {
                Err(ParseResult::Invalid)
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
        ']' | '[' => {
            *cmd = rest;
            match tokenf(cmd)? {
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
                _ => Err(ParseResult::Invalid),
            }
        }
        'g' => {
            *cmd = rest;
            match tokenf(cmd)? {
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
                _ => Err(ParseResult::Invalid),
            }
        }
        _ => {
            if register != Register::Default {
                Err(ParseResult::Invalid)
            } else {
                Ok(None)
            }
        }
    }
}

#[inline]
fn parse_replace(cmd: &mut &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let mul = parse_multiplier(cmd, vi);

    let (tok, rest) = peekf(cmd)?;
    match tok {
        'r' => {
            *cmd = rest;
            let tok = tokenf(cmd)?;
            Vim::Replace(mul.unwrap_or(1), tok).completed()
        }
        _ => Ok(None),
    }
}

#[inline]
fn parse_change(cmd: &mut &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let register = parse_register(cmd)?;
    let mul = parse_multiplier(cmd, vi);

    let (tok, rest) = peekf(cmd)?;
    match tok {
        'C' => Vim::Change(mul.unwrap_or(1), register, Motion::EndOfLine).completed(),
        's' => Vim::Change(mul.unwrap_or(1), register, Motion::Right).completed(),
        'S' => Vim::Change(mul.unwrap_or(1), register, Motion::EndOfLine).completed(),
        'c' => {
            *cmd = rest;
            match parse_motion_or_textobject(cmd, vi)? {
                Some((Vim::Move(mul2, motion), c)) => {
                    return Vim::Change(mul.unwrap_or(1) * mul2, register, motion)
                        .completed_with(c);
                }
                Some(..) => Err(ParseResult::Invalid)?,
                None => {}
            }
            if tokenf(cmd)? == 'c' {
                Vim::Change(mul.unwrap_or(1), register, Motion::FullLine).completed()
            } else {
                Err(ParseResult::Invalid)
            }
        }
        _ => Ok(None),
    }
}

#[inline]
fn parse_delete(cmd: &mut &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let register = parse_register(cmd)?;
    let mul = parse_multiplier(cmd, vi);

    let (tok, rest) = peekf(cmd)?;
    match tok {
        'D' => Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::EndOfLine).completed(),
        'x' => Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::Right).completed(),
        'X' => Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::Left).completed(),
        'd' => {
            *cmd = rest;
            match parse_motion_or_textobject(cmd, vi)? {
                Some((Vim::Move(mul2, motion), c)) => {
                    return Vim::Delete(mul.unwrap_or(1) * mul2, register, motion)
                        .completed_with(c);
                }
                Some(..) => Err(ParseResult::Invalid)?,
                None => {}
            }

            if tokenf(cmd)? == 'd' {
                Vim::Delete(mul.unwrap_or(1), register, Motion::FullLine).completed()
            } else {
                Err(ParseResult::Invalid)
            }
        }
        _ => Ok(None),
    }
}

#[inline]
fn parse_scroll(cmd: &mut &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let mul = parse_multiplier(cmd, vi);

    let (tok, rest) = peekf(cmd)?;
    match tok {
        'z' => {
            *cmd = rest;
            match tokenf(cmd)? {
                'z' => Vim::Scroll(1, Scrolling::MiddleOfScreen).completed(),
                't' => Vim::Scroll(1, Scrolling::TopOfScreen).completed(),
                'b' => Vim::Scroll(1, Scrolling::BottomOfScreen).completed(),
                _ => Err(ParseResult::Invalid),
            }
        }
        ctrl::Y => Vim::Scroll(mul.unwrap_or(1), Scrolling::Up).completed(),
        ctrl::E => Vim::Scroll(mul.unwrap_or(1), Scrolling::Down).completed(),
        ctrl::B => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageUp).completed(),
        ctrl::F => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageDown).completed(),
        _ => Ok(None),
    }
}

#[inline]
fn parse_visual(cmd: &mut &str) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let (tok, _rest) = peekf(cmd)?;
    match tok {
        'v' => Vim::Visual(VisualSelect::Chars).completed(),
        'V' => Vim::Visual(VisualSelect::Lines).completed(),
        ctrl::V => Vim::Visual(VisualSelect::Block).completed(),
        _ => Ok(None),
    }
}

#[inline]
fn parse_mark(cmd: &mut &str) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let (tok, rest) = peekf(cmd)?;
    match tok {
        'm' => {
            *cmd = rest;
            debug!("parse_mark {:?}", cmd);
            let r = match tokenf(cmd)? {
                tok @ 'a'..='z' => Vim::Mark(Mark::Char(tok)).completed(),
                '\'' | '`' => Vim::Mark(Mark::Jump).completed(),
                '[' => Vim::Mark(Mark::ChangeStart).completed(),
                ']' => Vim::Mark(Mark::ChangeEnd).completed(),
                '<' => Vim::Mark(Mark::VisualAnchor).completed(),
                '>' => Vim::Mark(Mark::VisualLead).completed(),
                '^' => Vim::Mark(Mark::Insert).completed(),
                _ => Err(ParseResult::Invalid),
            };
            debug!("=> mark {:?}", r);
            r
        }
        _ => Ok(None),
    }
}
