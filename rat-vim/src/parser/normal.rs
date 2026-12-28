//!
//! vim-cmd parser.
//!

use crate::VI;
use crate::parser::common::{
    parse_motion, parse_motion_or_textobject, parse_multiplier, parse_register,
};
use crate::parser::core::{peek, token};
use crate::parser::{Completeness, ParseResult, ctrl};
use crate::vim_data::{
    History, Mark, Motion, PasteOpt, PastePos, Register, Scrolling, Vim, VisualSelect,
};

#[inline]
pub fn parse_normal(cmd: &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    match peek!(cmd)? {
        ('0', _) => return Vim::Move(1, Motion::StartOfLine).completed(),
        _ => {}
    }

    if let Some(r) = parse_mark(cmd)? {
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
    }
}

#[inline]
fn parse_jump(cmd: &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let (mul, mut cmd) = parse_multiplier(cmd, vi);

    match token!(cmd)? {
        ctrl::O => return Vim::History(mul.unwrap_or(1), History::PrevJump).completed(),
        ctrl::I => return Vim::History(mul.unwrap_or(1), History::NextJump).completed(),
        _ => {}
    }
    Ok(None)
}

#[inline]
fn parse_other_edits(cmd: &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let (mul, mut cmd) = parse_multiplier(cmd, vi);
    match token!(cmd)? {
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
fn parse_yank(cmd: &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let (register, cmd) = parse_register(cmd)?;
    let (mul, mut cmd) = parse_multiplier(cmd, vi);

    match token!(cmd)? {
        'y' => {
            match parse_motion_or_textobject(cmd, vi)? {
                Some((Vim::Move(mul2, motion), c)) => {
                    return Vim::Yank(mul.unwrap_or(1) * mul2, register, motion).completed_with(c);
                }
                Some(..) => Err(ParseResult::Invalid)?,
                None => {}
            }
            if token!(cmd)? == 'y' {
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
        ']' | '[' => match token!(cmd)? {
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
        },
        'g' => match token!(cmd)? {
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
        },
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
fn parse_replace(cmd: &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let (mul, mut cmd) = parse_multiplier(cmd, vi);

    if token!(cmd)? != 'r' {
        return Ok(None);
    }
    let tok = token!(cmd)?;
    Vim::Replace(mul.unwrap_or(1), tok).completed()
}

#[inline]
fn parse_change(cmd: &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let (register, cmd) = parse_register(cmd)?;
    let (mul, mut cmd) = parse_multiplier(cmd, vi);

    match token!(cmd)? {
        'C' => Vim::Change(mul.unwrap_or(1), register, Motion::EndOfLine).completed(),
        's' => Vim::Change(mul.unwrap_or(1), register, Motion::Right).completed(),
        'S' => Vim::Change(mul.unwrap_or(1), register, Motion::EndOfLine).completed(),
        'c' => {
            match parse_motion_or_textobject(cmd, vi)? {
                Some((Vim::Move(mul2, motion), c)) => {
                    return Vim::Change(mul.unwrap_or(1) * mul2, register, motion)
                        .completed_with(c);
                }
                Some(..) => Err(ParseResult::Invalid)?,
                None => {}
            }
            if token!(cmd)? == 'c' {
                Vim::Change(mul.unwrap_or(1), register, Motion::FullLine).completed()
            } else {
                Err(ParseResult::Invalid)
            }
        }
        _ => Ok(None),
    }
}

#[inline]
fn parse_delete(cmd: &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let (register, cmd) = parse_register(cmd)?;
    let (mul, mut cmd) = parse_multiplier(cmd, vi);

    match token!(cmd)? {
        'D' => Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::EndOfLine).completed(),
        'x' => Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::Right).completed(),
        'X' => Vim::Delete(mul.unwrap_or(1), Register::Default, Motion::Left).completed(),
        'd' => {
            match parse_motion_or_textobject(cmd, vi)? {
                Some((Vim::Move(mul2, motion), c)) => {
                    return Vim::Delete(mul.unwrap_or(1) * mul2, register, motion)
                        .completed_with(c);
                }
                Some(..) => Err(ParseResult::Invalid)?,
                None => {}
            }

            if token!(cmd)? == 'd' {
                Vim::Delete(mul.unwrap_or(1), register, Motion::FullLine).completed()
            } else {
                Err(ParseResult::Invalid)
            }
        }
        _ => Ok(None),
    }
}

#[inline]
fn parse_scroll(cmd: &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let (mul, mut cmd) = parse_multiplier(cmd, vi);
    match token!(cmd)? {
        'z' => match token!(cmd)? {
            'z' => Vim::Scroll(1, Scrolling::MiddleOfScreen).completed(),
            't' => Vim::Scroll(1, Scrolling::TopOfScreen).completed(),
            'b' => Vim::Scroll(1, Scrolling::BottomOfScreen).completed(),
            _ => Err(ParseResult::Invalid),
        },
        ctrl::Y => Vim::Scroll(mul.unwrap_or(1), Scrolling::Up).completed(),
        ctrl::E => Vim::Scroll(mul.unwrap_or(1), Scrolling::Down).completed(),
        ctrl::B => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageUp).completed(),
        ctrl::F => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageDown).completed(),
        _ => Ok(None),
    }
}

#[inline]
fn parse_visual(mut cmd: &str) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    match token!(cmd)? {
        'v' => Vim::Visual(VisualSelect::Chars).completed(),
        'V' => Vim::Visual(VisualSelect::Lines).completed(),
        ctrl::V => Vim::Visual(VisualSelect::Block).completed(),
        _ => Ok(None),
    }
}

#[inline]
fn parse_mark(mut cmd: &str) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    if token!(cmd)? != 'm' {
        return Ok(None);
    };

    match token!(cmd)? {
        tok @ 'a'..'z' => Vim::Mark(Mark::Char(tok)).completed(),
        '\'' | '`' => Vim::Mark(Mark::Jump).completed(),
        '[' => Vim::Mark(Mark::ChangeStart).completed(),
        ']' => Vim::Mark(Mark::ChangeEnd).completed(),
        '<' => Vim::Mark(Mark::VisualAnchor).completed(),
        '>' => Vim::Mark(Mark::VisualLead).completed(),
        '^' => Vim::Mark(Mark::Insert).completed(),
        _ => Err(ParseResult::Invalid),
    }
}
