use crate::VI;
use crate::parser::common::{parse_motion_or_textobject, parse_register};
use crate::parser::core::{peek, token};
use crate::parser::{Completeness, ParseResult};
use crate::vim_data::{Motion, Register, Vim};

#[inline]
pub fn parse_visual(cmd: &str, vi: &mut VI) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    match peek!(cmd)? {
        ('0', _) => return Vim::Move(1, Motion::StartOfLine).completed(),
        _ => {}
    }

    let (register, mut cmd) = parse_register(cmd)?;
    match token!(cmd)? {
        'o' => {
            if register != Register::Default {
                Err(ParseResult::Invalid)?;
            }
            return Vim::VisualSwapLead.completed();
        }
        'O' => {
            if register != Register::Default {
                Err(ParseResult::Invalid)?;
            }
            return Vim::VisualSwapDiagonal.completed();
        }
        'd' => return Vim::Delete(1, register, Motion::Visual).completed(),
        'c' => return Vim::Change(1, register, Motion::Visual).completed(),
        'y' => return Vim::Yank(1, register, Motion::Visual).completed(),
        _ => {}
    };

    match parse_motion_or_textobject(cmd, vi)? {
        Some((Vim::Move(mul, motion), c)) => {
            return Vim::Move(mul, motion).completed_with(c);
        }
        Some(..) => Err(ParseResult::Invalid)?,
        None => {}
    }

    Ok(None)
}
