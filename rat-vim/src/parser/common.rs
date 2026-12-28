use crate::VI;
use crate::parser::core::{ch_next, peek, token};
use crate::parser::{Completeness, ParseResult, ctrl};
use crate::vim_data::{History, Mark, MarkOpt, Motion, Register, TxtObj, Vim};

#[inline]
pub fn parse_multiplier<'a>(mut cmd: &'a str, vi: &mut VI) -> (Option<u32>, &'a str) {
    let mut mul = vi.alloc_tmp();

    loop {
        let Some((tok, rest)) = ch_next(cmd) else {
            break;
        };
        if tok.is_ascii_digit() {
            cmd = rest;
            mul.push(tok);
        } else {
            break;
        }
    }

    let mul_u32 = mul.parse::<u32>().ok();

    vi.free_tmp(mul);

    (mul_u32, cmd)
}

pub fn parse_register(mut cmd: &str) -> Result<(Register, &str), ParseResult> {
    match peek!(cmd)? {
        ('"', rest) => {
            cmd = rest;
            let register = match token!(cmd) {
                Ok(tok @ 'a'..='z') => Register::Named(tok),
                Ok(tok @ 'A'..='Z') => Register::Append(tok.to_ascii_lowercase()),
                Ok(tok @ '0'..='9') => Register::Numbered(tok as u8 - b'0'),
                Ok('_') => Register::Sink,
                Ok('*' | '+') => Register::Clipboard,
                Ok('/') => Register::Match,
                Ok('.') => Register::Insert,
                Ok('%') => Register::File,
                Ok(':') => Register::Cmd,
                Err(e) => Err(e)?,
                _ => Err(ParseResult::Invalid)?,
            };
            Ok((register, cmd))
        }
        _ => {
            Ok((Register::Default, cmd)) //
        }
    }
}

#[inline]
pub(super) fn parse_motion_or_textobject(
    mul: Option<u32>,
    cmd: &str,
    vi: &mut VI,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    if let Some(r) = parse_motion(mul, cmd, vi)? {
        Ok(Some(r))
    } else if let Some(r) = parse_object(mul, cmd)? {
        Ok(Some(r))
    } else {
        Ok(None)
    }
}

#[inline]
pub(super) fn parse_object(
    mul: Option<u32>,
    mut cmd: &str,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    match token!(cmd)? {
        'a' => parse_exact_object(mul, TxtObj::A, cmd),
        'i' => parse_exact_object(mul, TxtObj::I, cmd),
        _ => Ok(None),
    }
}

#[inline]
pub(super) fn parse_motion(
    mul: Option<u32>,
    mut cmd: &str,
    vi: &mut VI,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    match token!(cmd)? {
        'h' => Vim::Move(mul.unwrap_or(1), Motion::Left).completed(),
        'l' => Vim::Move(mul.unwrap_or(1), Motion::Right).completed(),
        '-' | 'k' => Vim::Move(mul.unwrap_or(1), Motion::Up).completed(),
        '+' | 'j' | '\n' => Vim::Move(mul.unwrap_or(1), Motion::Down).completed(),
        '_' => Vim::Move(mul.unwrap_or(1).saturating_sub(1), Motion::Down).completed(),
        ctrl::U => Vim::Move(mul.unwrap_or(0), Motion::HalfPageUp).completed(),
        ctrl::D => Vim::Move(mul.unwrap_or(0), Motion::HalfPageDown).completed(),
        'H' => Vim::Move(mul.unwrap_or(0), Motion::ToTopOfScreen).completed(),
        'M' => Vim::Move(mul.unwrap_or(0), Motion::ToMiddleOfScreen).completed(),
        'L' => Vim::Move(mul.unwrap_or(0), Motion::ToBottomOfScreen).completed(),
        '|' => Vim::Move(mul.unwrap_or(0), Motion::ToCol).completed(),
        'w' => Vim::Move(mul.unwrap_or(1), Motion::NextWordStart).completed(),
        'b' => Vim::Move(mul.unwrap_or(1), Motion::PrevWORDStart).completed(),
        'e' => Vim::Move(mul.unwrap_or(1), Motion::NextWORDEnd).completed(),
        'G' => {
            if let Some(mul) = mul {
                Vim::Move(mul, Motion::ToLine).completed()
            } else {
                Vim::Move(1, Motion::EndOfFile).completed()
            }
        }
        '^' => Vim::Move(1, Motion::StartOfLineText).completed(),
        '$' => Vim::Move(mul.unwrap_or(1), Motion::EndOfLine).completed(),
        '%' => {
            if let Some(mul) = mul {
                Vim::Move(mul, Motion::ToLinePercent).completed()
            } else {
                Vim::Move(1, Motion::ToMatchingBrace).completed()
            }
        }

        'f' => {
            let tok = token!(cmd)?;
            Vim::Move(mul.unwrap_or(1), Motion::FindForward(tok)).completed()
        }
        'F' => {
            let tok = token!(cmd)?;
            Vim::Move(mul.unwrap_or(1), Motion::FindBack(tok)).completed()
        }
        't' => {
            let tok = token!(cmd)?;
            Vim::Move(mul.unwrap_or(1), Motion::FindTillForward(tok)).completed()
        }
        'T' => {
            let tok = token!(cmd)?;
            Vim::Move(mul.unwrap_or(1), Motion::FindTillBack(tok)).completed()
        }
        ';' => Vim::Move(mul.unwrap_or(1), Motion::FindRepeatNext).completed(),
        ',' => Vim::Move(mul.unwrap_or(1), Motion::FindRepeatPrev).completed(),
        '*' => Vim::Move(mul.unwrap_or(1), Motion::SearchWordForward).completed(),
        '#' => Vim::Move(mul.unwrap_or(1), Motion::SearchWordBackward).completed(),
        'n' => Vim::Move(mul.unwrap_or(1), Motion::SearchRepeatNext).completed(),
        'N' => Vim::Move(mul.unwrap_or(1), Motion::SearchRepeatPrev).completed(),

        '\'' => match token!(cmd)? {
            tok @ 'a'..='z' => {
                Vim::Move(1, Motion::ToMark(Mark::Char(tok), MarkOpt::Position)).completed()
            }
            '\'' | '`' => Vim::Move(1, Motion::ToMark(Mark::Jump, MarkOpt::Position)).completed(),
            '[' => Vim::Move(1, Motion::ToMark(Mark::ChangeStart, MarkOpt::Position)).completed(),
            ']' => Vim::Move(1, Motion::ToMark(Mark::ChangeEnd, MarkOpt::Position)).completed(),
            '<' => Vim::Move(1, Motion::ToMark(Mark::VisualAnchor, MarkOpt::Position)).completed(),
            '>' => Vim::Move(1, Motion::ToMark(Mark::VisualLead, MarkOpt::Position)).completed(),
            '^' => Vim::Move(1, Motion::ToMark(Mark::Insert, MarkOpt::Position)).completed(),
            _ => Err(ParseResult::Invalid),
        },
        '`' => match token!(cmd)? {
            tok @ 'a'..='z' => {
                Vim::Move(1, Motion::ToMark(Mark::Char(tok), MarkOpt::Line)).completed()
            }
            '\'' | '`' => Vim::Move(1, Motion::ToMark(Mark::Jump, MarkOpt::Line)).completed(),
            '[' => Vim::Move(1, Motion::ToMark(Mark::ChangeStart, MarkOpt::Line)).completed(),
            ']' => Vim::Move(1, Motion::ToMark(Mark::ChangeEnd, MarkOpt::Line)).completed(),
            '<' => Vim::Move(1, Motion::ToMark(Mark::VisualAnchor, MarkOpt::Line)).completed(),
            '>' => Vim::Move(1, Motion::ToMark(Mark::VisualLead, MarkOpt::Line)).completed(),
            '^' => Vim::Move(1, Motion::ToMark(Mark::Insert, MarkOpt::Line)).completed(),
            _ => Err(ParseResult::Invalid),
        },
        // todo: move
        ctrl::O => Vim::History(mul.unwrap_or(1), History::PrevJump).completed(),
        ctrl::I => Vim::History(mul.unwrap_or(1), History::NextJump).completed(),

        '/' => 'f: {
            let mut buf = vi.alloc_tmp();
            loop {
                let tok = token!(break cmd);
                if tok == '\n' {
                    break 'f Vim::Move(mul.unwrap_or(1), Motion::SearchForward(buf)).completed();
                } else {
                    buf.push(tok);
                }
            }
            Vim::Move(mul.unwrap_or(1), Motion::SearchForward(buf)).preliminary()
        }
        '?' => 'f: {
            let mut buf = vi.alloc_tmp();
            loop {
                let tok = token!(break cmd);
                if tok == '\n' {
                    break 'f Vim::Move(mul.unwrap_or(1), Motion::SearchBack(buf)).completed();
                } else {
                    buf.push(tok);
                }
            }
            Vim::Move(mul.unwrap_or(1), Motion::SearchBack(buf)).preliminary()
        }
        _ => Ok(None),
    }
}

#[inline]
fn parse_exact_object(
    mul: Option<u32>,
    txo: TxtObj,
    mut cmd: &str,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    match token!(cmd)? {
        'w' => Vim::Move(mul.unwrap_or(1), Motion::Word(txo)).completed(),
        'W' => Vim::Move(mul.unwrap_or(1), Motion::WORD(txo)).completed(),
        's' => Vim::Move(mul.unwrap_or(1), Motion::Sentence(txo)).completed(),
        'p' => Vim::Move(mul.unwrap_or(1), Motion::Paragraph(txo)).completed(),
        't' => Vim::Move(mul.unwrap_or(1), Motion::Tagged(txo)).completed(),
        ']' | '[' => Vim::Move(mul.unwrap_or(1), Motion::Bracket(txo)).completed(),
        ')' | '(' | 'b' => Vim::Move(mul.unwrap_or(1), Motion::Parenthesis(txo)).completed(),
        '}' | '{' | 'B' => Vim::Move(mul.unwrap_or(1), Motion::Brace(txo)).completed(),
        tok @ ('\'' | '"' | '`') => {
            Vim::Move(mul.unwrap_or(1), Motion::Quoted(tok, txo)).completed()
        }
        '>' | '<' => Vim::Move(mul.unwrap_or(1), Motion::Angled(txo)).completed(),
        _ => Err(ParseResult::Invalid),
    }
}
