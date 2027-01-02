use crate::VI;
use crate::parser::common::{parse_motion_or_textobject, parse_register};
use crate::parser::core::peekf;
use crate::parser::{Completeness, ParseResult};
use crate::vim_data::{Motion, Register, Vim};

#[inline]
pub fn parse_visual(
    mut cmd: &str,
    vi: &mut VI,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let cmd = &mut cmd;

    match peekf(cmd)? {
        ('0', _) => return Vim::Move(1, Motion::StartOfLine).completed(),
        _ => {}
    }

    match parse_motion_or_textobject(cmd, vi)? {
        Some((Vim::Move(mul, motion), c)) => {
            return Vim::Move(mul, motion).completed_with(c);
        }
        Some(..) => Err(ParseResult::Invalid)?,
        None => {}
    }
    let register = parse_register(cmd)?;

    let (tok, rest) = peekf(cmd)?;
    *cmd = rest;
    match tok {
        'o' => {
            if register != Register::Default {
                Err(ParseResult::Invalid)?;
            }
            Vim::VisualSwapLead.completed()
        }
        'O' => {
            if register != Register::Default {
                Err(ParseResult::Invalid)?;
            }
            Vim::VisualSwapDiagonal.completed()
        }
        'd' => Vim::Delete(1, register, Motion::Visual).completed(),
        'c' => Vim::Change(1, register, Motion::Visual).completed(),
        'y' => Vim::Yank(1, register, Motion::Visual).completed(),
        _ => Ok(None),
    }
}
