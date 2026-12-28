use crate::VI;
use crate::parser::common::{parse_motion_or_textobject, parse_multiplier};
use crate::parser::core::{peek, token};
use crate::parser::{Completeness, ParseResult};
use crate::vim_data::{Motion, Register, Vim};

#[inline]
pub fn parse_visual(
    mut cmd: &str,
    vi: &mut VI,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    match peek!(cmd)? {
        ('0', _) => return Vim::Move(1, Motion::StartOfLine).completed(),
        _ => {}
    }

    let (mul, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    match parse_motion_or_textobject(mul, cmd, vi)? {
        Some((Vim::Move(mul, motion), c)) => {
            return Vim::Move(mul, motion).completed_with(c);
        }
        Some(..) => Err(ParseResult::Invalid)?,
        None => {}
    }

    // todo: register

    match token!(cmd)? {
        'o' => Vim::VisualSwapLead.completed(),
        'O' => Vim::VisualSwapDiagonal.completed(),
        'd' => Vim::Delete(1, Register::Default, Motion::Visual).completed(),
        'c' => Vim::Change(1, Register::Default, Motion::Visual).completed(),
        'y' => Vim::Yank(1, Register::Default, Motion::Visual).completed(),
        '"' => {
            if token!(cmd)? != '*' {
                Err(ParseResult::Invalid)?;
            }
            if token!(cmd)? != 'y' {
                Err(ParseResult::Invalid)?;
            }
            Vim::Yank(1, Register::Clipboard, Motion::Visual).completed()
        }
        _ => Ok(None),
    }
}
