use crate::VI;
use crate::parser::core::{ch_next, peekf, tokenf};
use crate::parser::{Completeness, ParseResult, ctrl};
use crate::vim_data::{Mark, MarkOpt, Motion, Register, TxtObj, Vim};

#[inline]
pub fn parse_multiplier<'a>(cmd: &mut &'a str, vi: &mut VI) -> Option<u32> {
    let mut mul = vi.tmp.alloc_str();

    loop {
        let Some((tok, rest)) = ch_next(cmd) else {
            break;
        };
        if tok.is_ascii_digit() {
            *cmd = rest;
            mul.push(tok);
        } else {
            break;
        }
    }

    let mul_u32 = mul.parse::<u32>().ok();

    vi.tmp.free_str(mul);

    mul_u32
}

pub fn parse_register(cmd: &mut &str) -> Result<Register, ParseResult> {
    match peekf(cmd)? {
        ('"', rest) => {
            *cmd = rest;
            let register = match tokenf(cmd) {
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
            Ok(register)
        }
        _ => {
            Ok(Register::Default) //
        }
    }
}

#[inline]
pub fn parse_motion_or_textobject(
    cmd: &mut &str,
    vi: &mut VI,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    if let Some(r) = parse_motion(cmd, vi)? {
        Ok(Some(r))
    } else if let Some(r) = parse_object(cmd, vi)? {
        Ok(Some(r))
    } else {
        Ok(None)
    }
}

#[inline]
pub fn parse_object(
    cmd: &mut &str,
    vi: &mut VI,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let mul = parse_multiplier(cmd, vi);
    match tokenf(cmd)? {
        'a' => parse_exact_object(mul, TxtObj::A, cmd),
        'i' => parse_exact_object(mul, TxtObj::I, cmd),
        _ => Ok(None),
    }
}

#[inline]
pub fn parse_motion(
    cmd: &mut &str,
    vi: &mut VI,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    let mul = parse_multiplier(cmd, vi);

    let (tok, rest) = peekf(cmd)?;
    match tok {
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
            *cmd = rest;
            let tok = tokenf(cmd)?;
            Vim::Move(mul.unwrap_or(1), Motion::FindForward(tok)).completed()
        }
        'F' => {
            *cmd = rest;
            let tok = tokenf(cmd)?;
            Vim::Move(mul.unwrap_or(1), Motion::FindBack(tok)).completed()
        }
        't' => {
            *cmd = rest;
            let tok = tokenf(cmd)?;
            Vim::Move(mul.unwrap_or(1), Motion::FindTillForward(tok)).completed()
        }
        'T' => {
            *cmd = rest;
            let tok = tokenf(cmd)?;
            Vim::Move(mul.unwrap_or(1), Motion::FindTillBack(tok)).completed()
        }
        ';' => Vim::Move(mul.unwrap_or(1), Motion::FindRepeatNext).completed(),
        ',' => Vim::Move(mul.unwrap_or(1), Motion::FindRepeatPrev).completed(),
        '*' => Vim::Move(mul.unwrap_or(1), Motion::SearchWordForward).completed(),
        '#' => Vim::Move(mul.unwrap_or(1), Motion::SearchWordBackward).completed(),
        'n' => Vim::Move(mul.unwrap_or(1), Motion::SearchRepeatNext).completed(),
        'N' => Vim::Move(mul.unwrap_or(1), Motion::SearchRepeatPrev).completed(),

        '\'' => {
            *cmd = rest;
            match tokenf(cmd)? {
                tok @ 'a'..='z' => {
                    Vim::Move(1, Motion::ToMark(Mark::Char(tok), MarkOpt::Position)).completed()
                }
                '\'' | '`' => {
                    Vim::Move(1, Motion::ToMark(Mark::Jump, MarkOpt::Position)).completed()
                }
                '[' => {
                    Vim::Move(1, Motion::ToMark(Mark::ChangeStart, MarkOpt::Position)).completed()
                }
                ']' => Vim::Move(1, Motion::ToMark(Mark::ChangeEnd, MarkOpt::Position)).completed(),
                '<' => {
                    Vim::Move(1, Motion::ToMark(Mark::VisualAnchor, MarkOpt::Position)).completed()
                }
                '>' => {
                    Vim::Move(1, Motion::ToMark(Mark::VisualLead, MarkOpt::Position)).completed()
                }
                '^' => Vim::Move(1, Motion::ToMark(Mark::Insert, MarkOpt::Position)).completed(),
                _ => Err(ParseResult::Invalid),
            }
        }
        '`' => {
            *cmd = rest;
            match tokenf(cmd)? {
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
            }
        }
        '/' => 'f: {
            *cmd = rest;
            let mut buf = vi.tmp.alloc_str();
            loop {
                match tokenf(cmd) {
                    Ok('\n') => {
                        break 'f Vim::Move(mul.unwrap_or(1), Motion::SearchForward(buf))
                            .completed();
                    }
                    Ok(tok) => {
                        buf.push(tok);
                    }
                    Err(_) => break,
                }
            }
            Vim::Move(mul.unwrap_or(1), Motion::SearchForward(buf)).preliminary()
        }
        '?' => 'f: {
            *cmd = rest;
            let mut buf = vi.tmp.alloc_str();
            loop {
                match tokenf(cmd) {
                    Ok('\n') => {
                        break 'f Vim::Move(mul.unwrap_or(1), Motion::SearchBack(buf)).completed();
                    }
                    Ok(tok) => buf.push(tok),
                    Err(_) => break,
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
    cmd: &mut &str,
) -> Result<Option<(Vim, Completeness)>, ParseResult> {
    match tokenf(cmd)? {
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
