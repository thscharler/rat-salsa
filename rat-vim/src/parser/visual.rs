use crate::VI;
use crate::parser::ParseResult;
use crate::parser::common::{parse_motion_or_textobject, parse_multiplier};
use crate::parser::core::{peek, token};
use crate::vim_data::{Motion, Register, Vim};

#[inline]
pub fn parse_visual(mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    match peek!(cmd) {
        ('0', _) => return Vim::Move(1, Motion::StartOfLine).completed(),
        _ => {}
    }

    let (mul, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    match parse_motion_or_textobject(mul, cmd, vi) {
        ParseResult::Break(Vim::Move(mul, motion), c) => {
            return Vim::Move(mul, motion).completed_with(c);
        }
        ParseResult::Break(..) => return ParseResult::Invalid,
        ParseResult::Incomplete => return ParseResult::Incomplete,
        ParseResult::Invalid => return ParseResult::Invalid,
        ParseResult::Continue => {}
    }

    // todo: register

    match token!(cmd) {
        'o' => Vim::VisualSwapLead.completed(),
        'O' => Vim::VisualSwapDiagonal.completed(),
        'd' => Vim::Delete(1, Register::Default, Motion::Visual).completed(),
        'c' => Vim::Change(1, Motion::Visual).completed(),
        'y' => Vim::Yank(1, Register::Default, Motion::Visual).completed(),
        '"' => {
            if token!(cmd) != '*' {
                return ParseResult::Invalid;
            }
            if token!(cmd) != 'y' {
                return ParseResult::Invalid;
            }
            Vim::Yank(1, Register::Clipboard, Motion::Visual).completed()
        }
        _ => ParseResult::Continue,
    }
}
