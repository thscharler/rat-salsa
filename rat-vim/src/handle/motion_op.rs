use crate::TextPosition;
use crate::VI;
use crate::error::VimError;
use crate::handle::query::*;
use crate::vim_data::{Motion, TxtObj};
use rat_widget::text::TextRange;
use rat_widget::textarea::TextAreaState;
use std::ops::Range;

/// Range for a delete operation.
pub fn move_range(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextRange>, VimError> {
    let m = match motion {
        Motion::Visual => Err(VimError::InvalidCommand)?,
        Motion::Left => Some(pos_to_range(q_move_left(mul, state))),
        Motion::Right => Some(pos_to_range(q_move_right(mul, state))),
        Motion::Up => Some(pos_to_range(q_move_up(mul, state))),
        Motion::Down => Some(pos_to_range(q_move_down(mul, state))),
        Motion::HalfPageUp => Some(pos_to_range(q_half_page_up(mul, state, vi))),
        Motion::HalfPageDown => Some(pos_to_range(q_half_page_down(mul, state, vi))),
        Motion::ToTopOfScreen => Err(VimError::Unimplemented)?,
        Motion::ToMiddleOfScreen => Err(VimError::Unimplemented)?,
        Motion::ToBottomOfScreen => Err(VimError::Unimplemented)?,
        Motion::ToCol => Some(pos_to_range(q_col(mul, state))),
        Motion::ToLine => Some(pos_to_range(q_line(mul, state))),
        Motion::ToLinePercent => Some(pos_to_range(q_line_percent(mul, state))),
        Motion::ToMatchingBrace => opt_to_range(q_matching_brace(state)),
        Motion::ToMark(mark, line) => opt_to_range(q_mark(*mark, *line, state, vi)),
        Motion::StartOfFile => Some(pos_to_range(q_start_of_file())),
        Motion::EndOfFile => Some(pos_to_range(q_end_of_file(state))),
        Motion::NextWordStart => Some(pos_to_range(q_next_word_start(mul, state))),
        Motion::PrevWordStart => Some(pos_to_range(q_prev_word_start(mul, state))),
        Motion::NextWordEnd => Some(pos_to_range(q_next_word_end(mul, state))),
        Motion::PrevWordEnd => Some(pos_to_range(q_prev_word_end(mul, state))),
        Motion::NextWORDStart => Some(pos_to_range(q_next_bigword_start(mul, state))),
        Motion::PrevWORDStart => Some(pos_to_range(q_prev_bigword_start(mul, state))),
        Motion::NextWORDEnd => Some(pos_to_range(q_next_bigword_end(mul, state))),
        Motion::PrevWORDEnd => Some(pos_to_range(q_prev_bigword_end(mul, state))),
        Motion::StartOfLine => Some(pos_to_range(q_start_of_line(state))),
        Motion::EndOfLine => Some(pos_to_range(q_end_of_line(mul, state))),
        Motion::StartOfLineText => Some(pos_to_range(q_start_of_text(state))),
        Motion::EndOfLineText => Some(pos_to_range(q_end_of_text(mul, state))),
        Motion::PrevParagraph => Some(pos_to_range(q_prev_paragraph(mul, state))),
        Motion::NextParagraph => Some(pos_to_range(q_next_paragraph(mul, TxtObj::A, state))),
        Motion::PrevSentence => Some(pos_to_range(q_prev_sentence(mul, TxtObj::A, state))),
        Motion::NextSentence => Some(pos_to_range(q_next_sentence(mul, TxtObj::I, state))),
        Motion::FindForward(f) => opt_to_range(q_find_fwd(mul, *f, state, vi)),
        Motion::FindBack(f) => opt_to_range(q_find_back(mul, *f, state, vi)),
        Motion::FindTillForward(f) => opt_to_range(q_till_fwd(mul, *f, state, vi)),
        Motion::FindTillBack(f) => opt_to_range(q_till_back(mul, *f, state, vi)),
        Motion::FindRepeatNext => opt_to_range(q_find_repeat_fwd(mul, state, vi)),
        Motion::FindRepeatPrev => opt_to_range(q_find_repeat_back(mul, state, vi)),
        Motion::SearchWordForward => q_search_word_fwd(mul, state, vi)?,
        Motion::SearchWordBackward => q_search_word_back(mul, state, vi)?,
        Motion::SearchForward(term) => q_search_fwd(mul, term, false, state, vi)?,
        Motion::SearchBack(term) => q_search_back(mul, term, false, state, vi)?,
        Motion::SearchRepeatNext => q_search_repeat_fwd(mul, state, vi),
        Motion::SearchRepeatPrev => q_search_repeat_back(mul, state, vi),
        Motion::FullLine => Some(pos_to_range(q_start_of_next_line(mul, state))),
        Motion::Word(to) => Some(pos_to_range(q_end_of_word(mul, *to, state))),
        Motion::WORD(to) => Some(pos_to_range(q_end_of_bigword(mul, *to, state))),
        Motion::Sentence(to) => Some(pos_to_range(q_next_sentence(mul, *to, state))),
        Motion::Paragraph(to) => Some(pos_to_range(q_next_paragraph(mul, *to, state))),
        Motion::Bracket(_to) => Err(VimError::Unimplemented)?,
        Motion::Parenthesis(_to) => Err(VimError::Unimplemented)?,
        Motion::Angled(_to) => Err(VimError::Unimplemented)?,
        Motion::Tagged(_to) => Err(VimError::Unimplemented)?,
        Motion::Brace(_to) => Err(VimError::Unimplemented)?,
        Motion::Quoted(_c, _to) => Err(VimError::Unimplemented)?,
    };
    Ok(m)
}

/// Range for a delete operation.
pub fn delete_range(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<Range<TextPosition>>, VimError> {
    let start = motion_start_position(motion, state)?;
    let end = match motion {
        Motion::NextWordStart => Some(q_next_word_end(mul, state)),
        _ => motion_end_position(mul, motion, state, vi)?,
    };
    Ok(start_end_to_range(start, end))
}

/// Get the text-range for the motion.
pub fn yank_range(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<Range<TextPosition>>, VimError> {
    let start = motion_start_position(motion, state)?;
    let end = motion_end_position(mul, motion, state, vi)?;
    Ok(start_end_to_range(start, end))
}

/// Range for a change.
pub fn change_range(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<Range<TextPosition>>, VimError> {
    let start = motion_start_position(motion, state)?;
    let end = match motion {
        Motion::NextWordStart => Some(q_next_word_end(mul, state)),
        Motion::FullLine => Some(q_end_of_line(mul, state)),
        _ => motion_end_position(mul, motion, state, vi)?,
    };
    Ok(start_end_to_range(start, end))
}

/// Get the start position for the given motion.
pub fn motion_start_position(
    motion: &Motion,
    state: &mut TextAreaState,
) -> Result<TextPosition, VimError> {
    match motion {
        Motion::Visual => Err(VimError::InvalidCommand),
        Motion::FullLine => Ok(q_start_of_line(state)),
        Motion::Word(to) => Ok(q_start_of_word(*to, state)),
        Motion::WORD(to) => Ok(q_start_of_bigword(*to, state)),
        Motion::Sentence(to) => Ok(q_prev_sentence(1, *to, state)),
        Motion::Paragraph(_) => Ok(q_prev_paragraph(1, state)),
        Motion::Bracket(_to) => Err(VimError::Unimplemented),
        Motion::Parenthesis(_to) => Err(VimError::Unimplemented),
        Motion::Angled(_to) => Err(VimError::Unimplemented),
        Motion::Tagged(_to) => Err(VimError::Unimplemented),
        Motion::Brace(_to) => Err(VimError::Unimplemented),
        Motion::Quoted(_c, _to) => Err(VimError::Unimplemented),
        _ => Ok(state.cursor()),
    }
}

/// Get the end-position for the given motion.
pub fn motion_end_position(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<Option<TextPosition>, VimError> {
    match motion {
        Motion::Visual => Err(VimError::InvalidCommand),
        Motion::Left => Ok(Some(q_move_left(mul, state))),
        Motion::Right => Ok(Some(q_move_right(mul, state))),
        Motion::Up => Ok(Some(q_move_up(mul, state))),
        Motion::Down => Ok(Some(q_move_down(mul, state))),
        Motion::HalfPageUp => Ok(Some(q_half_page_up(mul, state, vi))),
        Motion::HalfPageDown => Ok(Some(q_half_page_down(mul, state, vi))),
        Motion::ToTopOfScreen => Err(VimError::Unimplemented),
        Motion::ToMiddleOfScreen => Err(VimError::Unimplemented),
        Motion::ToBottomOfScreen => Err(VimError::Unimplemented),
        Motion::ToCol => Ok(Some(q_col(mul, state))),
        Motion::ToLine => Ok(Some(q_line(mul, state))),
        Motion::ToLinePercent => Ok(Some(q_line_percent(mul, state))),
        Motion::ToMatchingBrace => Ok(q_matching_brace(state)),
        Motion::ToMark(mark, line) => Ok(q_mark(*mark, *line, state, vi)),
        Motion::StartOfFile => Ok(Some(q_start_of_file())),
        Motion::EndOfFile => Ok(Some(q_end_of_file(state))),
        Motion::NextWordStart => Ok(Some(q_next_word_start(mul, state))),
        Motion::PrevWordStart => Ok(Some(q_prev_word_start(mul, state))),
        Motion::NextWordEnd => Ok(Some(q_next_word_end(mul, state))),
        Motion::PrevWordEnd => Ok(Some(q_prev_word_end(mul, state))),
        Motion::NextWORDStart => Ok(Some(q_next_bigword_start(mul, state))),
        Motion::PrevWORDStart => Ok(Some(q_prev_bigword_start(mul, state))),
        Motion::NextWORDEnd => Ok(Some(q_next_bigword_end(mul, state))),
        Motion::PrevWORDEnd => Ok(Some(q_prev_bigword_end(mul, state))),
        Motion::StartOfLine => Ok(Some(q_start_of_line(state))),
        Motion::EndOfLine => Ok(Some(q_end_of_line(mul, state))),
        Motion::StartOfLineText => Ok(Some(q_start_of_text(state))),
        Motion::EndOfLineText => Ok(Some(q_end_of_text(mul, state))),
        Motion::PrevParagraph => Ok(Some(q_prev_paragraph(mul, state))),
        Motion::NextParagraph => Ok(Some(q_next_paragraph(mul, TxtObj::A, state))),
        Motion::PrevSentence => Ok(Some(q_prev_sentence(mul, TxtObj::A, state))),
        Motion::NextSentence => Ok(Some(q_next_sentence(mul, TxtObj::I, state))),
        Motion::FindForward(f) => Ok(q_find_fwd(mul, *f, state, vi)),
        Motion::FindBack(f) => Ok(q_find_back(mul, *f, state, vi)),
        Motion::FindTillForward(f) => Ok(q_till_fwd(mul, *f, state, vi)),
        Motion::FindTillBack(f) => Ok(q_till_back(mul, *f, state, vi)),
        Motion::FindRepeatNext => Ok(q_find_repeat_fwd(mul, state, vi)),
        Motion::FindRepeatPrev => Ok(q_find_repeat_back(mul, state, vi)),
        Motion::SearchWordForward => Ok(q_search_word_fwd(mul, state, vi)?.map(|v| v.start)),
        Motion::SearchWordBackward => Ok(q_search_word_back(mul, state, vi)?.map(|v| v.start)),
        Motion::SearchForward(term) => {
            Ok(q_search_fwd(mul, term, false, state, vi)?.map(|v| v.start))
        }
        Motion::SearchBack(term) => {
            Ok(q_search_back(mul, term, false, state, vi)?.map(|v| v.start))
        }
        Motion::SearchRepeatNext => Ok(q_search_repeat_fwd(mul, state, vi).map(|v| v.start)),
        Motion::SearchRepeatPrev => Ok(q_search_repeat_back(mul, state, vi).map(|v| v.start)),
        Motion::FullLine => Ok(Some(q_start_of_next_line(mul, state))),
        Motion::Word(to) => Ok(Some(q_end_of_word(mul, *to, state))),
        Motion::WORD(to) => Ok(Some(q_end_of_bigword(mul, *to, state))),
        Motion::Sentence(to) => Ok(Some(q_next_sentence(mul, *to, state))),
        Motion::Paragraph(to) => Ok(Some(q_next_paragraph(mul, *to, state))),
        Motion::Bracket(_to) => Err(VimError::Unimplemented),
        Motion::Parenthesis(_to) => Err(VimError::Unimplemented),
        Motion::Angled(_to) => Err(VimError::Unimplemented),
        Motion::Tagged(_to) => Err(VimError::Unimplemented),
        Motion::Brace(_to) => Err(VimError::Unimplemented),
        Motion::Quoted(_c, _to) => Err(VimError::Unimplemented),
    }
}

/// Is the motion a positional jump or a gradual change.
pub fn is_motion_a_jump(motion: &Motion) -> bool {
    match motion {
        Motion::Visual => unreachable!(),
        Motion::Left => false,
        Motion::Right => false,
        Motion::Up => false,
        Motion::Down => false,
        Motion::HalfPageUp => false,
        Motion::HalfPageDown => false,
        Motion::ToTopOfScreen => true,
        Motion::ToMiddleOfScreen => true,
        Motion::ToBottomOfScreen => true,
        Motion::ToCol => false,
        Motion::ToLine => true,
        Motion::ToLinePercent => true,
        Motion::ToMatchingBrace => true,
        Motion::ToMark(_, _) => true,
        Motion::StartOfFile => false,
        Motion::EndOfFile => true,
        Motion::NextWordStart => false,
        Motion::PrevWordStart => false,
        Motion::NextWordEnd => false,
        Motion::PrevWordEnd => false,
        Motion::NextWORDStart => false,
        Motion::PrevWORDStart => false,
        Motion::NextWORDEnd => false,
        Motion::PrevWORDEnd => false,
        Motion::StartOfLine => false,
        Motion::EndOfLine => false,
        Motion::StartOfLineText => false,
        Motion::EndOfLineText => false,
        Motion::PrevParagraph => true,
        Motion::NextParagraph => true,
        Motion::PrevSentence => true,
        Motion::NextSentence => true,
        Motion::FindForward(_) => false,
        Motion::FindBack(_) => false,
        Motion::FindTillForward(_) => false,
        Motion::FindTillBack(_) => false,
        Motion::FindRepeatNext => false,
        Motion::FindRepeatPrev => false,
        Motion::SearchWordForward => true,
        Motion::SearchWordBackward => true,
        Motion::SearchForward(_) => true,
        Motion::SearchBack(_) => true,
        Motion::SearchRepeatNext => true,
        Motion::SearchRepeatPrev => true,
        Motion::FullLine => false,
        Motion::Word(_) => false,
        Motion::WORD(_) => false,
        Motion::Sentence(_) => false,
        Motion::Paragraph(_) => false,
        Motion::Bracket(_) => false,
        Motion::Parenthesis(_) => false,
        Motion::Angled(_) => false,
        Motion::Tagged(_) => false,
        Motion::Brace(_) => false,
        Motion::Quoted(_, _) => false,
    }
}

/// Convert a single position to a TextRange
#[inline]
fn pos_to_range(pos: TextPosition) -> TextRange {
    TextRange::new(pos, pos)
}

/// Convert a single position to a TextRange
#[inline]
fn opt_to_range(pos: Option<TextPosition>) -> Option<TextRange> {
    if let Some(pos) = pos {
        Some(TextRange::new(pos, pos))
    } else {
        None
    }
}

/// Convert the positions to a TextRange.
#[inline]
pub fn start_end_to_range(
    start: TextPosition,
    end: Option<TextPosition>,
) -> Option<Range<TextPosition>> {
    if let Some(end) = end {
        if start > end {
            Some(end..start)
        } else {
            Some(start..end)
        }
    } else {
        None
    }
}
