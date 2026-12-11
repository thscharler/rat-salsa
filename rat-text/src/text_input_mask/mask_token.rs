//! Gives access to the data-model the format-string
//! is parsed into.
//!
//! This is used by date_input to directly create the
//! input-mask from the chrono format-string, bypassing
//! the text-input-mask parsing.
//!

use crate::_private::NonExhaustive;
use crate::upos_type;
#[cfg(debug_assertions)]
use std::collections::HashSet;
use std::fmt;
use std::fmt::{Debug, Display, Formatter};

/// Edit direction for part of a mask.
/// Numeric values can switch between right-to-left (integer part) and left-to-right (fraction).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EditDirection {
    Ltor,
    Rtol,
}

/// One char of the input mask.
#[allow(variant_size_differences)]
#[derive(Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Mask {
    /// 0-9, display 0
    Digit0(EditDirection),
    /// 0-9, display space
    Digit(EditDirection),
    /// 0-9;sign, display space
    Numeric(EditDirection),
    /// Decimal separator
    DecimalSep,
    /// Decimal grouping char
    GroupingSep,
    /// Sign
    Sign,
    /// Sign with positive values shown as '+'
    Plus,
    /// Hex digit.
    Hex0,
    /// Hex digit or space.
    Hex,
    /// Oct digit.
    Oct0,
    /// Oct digit or space.
    Oct,
    /// Decimal digit.
    Dec0,
    /// Decimal digit or space.
    Dec,
    /// Any letter. [char::is_alphabetic]
    Letter,
    /// Any letter or digit. [char::is_alphanumeric]
    LetterOrDigit,
    /// Any letter, digit or space. [char::is_alphanumeric] | `c == ' '`
    LetterDigitSpace,
    /// Accepts everything.
    AnyChar,
    /// Denoted separator.
    Separator(Box<str>),
    /// None indicator for the char before position 0 and
    /// at position `s.len()`
    #[default]
    None,
}

/// The mask-token sees the input-string from the
/// view of the input-cursor.
///
/// From this perspective there is a mask for
/// the `right` character and the ability to `peek_left`
/// for some calls.
///
/// The full input mask is split into sections that can
/// be addressed as a unit (e.g. a number) via the api.
///
/// The section can again have subsections that are a
/// run of MaskTokens of similar kind
/// (e.g. the integer digits + decimal group chars).
///
/// Each MaskToken holds the section and subsection it belongs to.
///
/// Section forms groups of
/// * Digit0, Digit, Numeric, GroupingSep, Sign, Plus, DecimalSep
/// * Hex0, Hex, Oct0, Oct, Dec0, Dec, Letter, LetterOrDigit,
///   LetterDigitSpace, AnyChar
/// * Separator
///
/// Subsection forms groups of
/// * Digit0, Digit, Numeric, GroupingSep
/// * Sign
/// * Plus
/// * DecimalSep
/// * Hex0, Hex
/// * Oct0, Oct
/// * Dec0, Dec
/// * Letter, LetterOrDigit, LetterDigitSpace, AnyChar
/// * Separator
///
#[derive(Clone, PartialEq, Eq)]
pub struct MaskToken {
    /// Section number running from 0..n
    pub sec_id: u16,
    /// Start of the section this belongs to.
    pub sec_start: upos_type,
    /// End of the section this belongs to.
    /// Forms a range sec_start..sec_end.
    pub sec_end: upos_type,
    /// Subsection number.
    pub sub_id: u16,
    /// Start of a part of a section.
    pub sub_start: upos_type,
    /// End of a part of a section.
    /// Forms a range sub_start..sub_end.
    pub sub_end: upos_type,

    /// Token/char left of the cursor.
    /// Must match the previous MaskToken in the Vec or be None.
    pub peek_left: Mask,
    /// Token/char right of the cursor. None at the end.
    pub right: Mask,

    /// Default value for a token.
    pub edit: Box<str>,

    pub non_exhaustive: NonExhaustive,
}

impl Debug for EditDirection {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                EditDirection::Ltor => ">",
                EditDirection::Rtol => "<",
            }
        )
    }
}

impl Display for Mask {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let s = match self {
            Mask::Digit0(_) => "0",
            Mask::Digit(_) => "9",
            Mask::Numeric(_) => "#",
            Mask::DecimalSep => ".",
            Mask::GroupingSep => ",",
            Mask::Sign => "-",
            Mask::Plus => "+",
            Mask::Hex0 => "H",
            Mask::Hex => "h",
            Mask::Oct0 => "O",
            Mask::Oct => "o",
            Mask::Dec0 => "D",
            Mask::Dec => "d",
            Mask::Letter => "l",
            Mask::LetterOrDigit => "a",
            Mask::LetterDigitSpace => "c",
            Mask::AnyChar => "_",
            Mask::Separator(s) => {
                write!(f, "\\")?;
                s
            }
            Mask::None => "",
        };
        write!(f, "{}", s)
    }
}

impl Debug for Mask {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Mask::Digit0(d) => {
                write!(f, "0{:?}", d)
            }
            Mask::Digit(d) => {
                write!(f, "9{:?}", d)
            }
            Mask::Numeric(d) => {
                write!(f, "#{:?}", d)
            }
            Mask::DecimalSep => write!(f, "."),
            Mask::GroupingSep => write!(f, ","),
            Mask::Sign => write!(f, "-"),
            Mask::Plus => write!(f, "+"),
            Mask::Hex0 => write!(f, "H"),
            Mask::Hex => write!(f, "h"),
            Mask::Oct0 => write!(f, "O"),
            Mask::Oct => write!(f, "o"),
            Mask::Dec0 => write!(f, "D"),
            Mask::Dec => write!(f, "d"),
            Mask::Letter => write!(f, "l"),
            Mask::LetterOrDigit => write!(f, "a"),
            Mask::LetterDigitSpace => write!(f, "c"),
            Mask::AnyChar => write!(f, "_"),
            Mask::Separator(s) => {
                write!(f, "{:?}", s)
            }
            Mask::None => write!(f, ""),
        }
    }
}

impl EditDirection {
    pub(crate) fn is_ltor(&self) -> bool {
        *self == EditDirection::Ltor
    }

    pub(crate) fn is_rtol(&self) -> bool {
        *self == EditDirection::Rtol
    }
}

impl Mask {
    /// is not editable. the last field of the mask at position txt.len() can not be edited,
    /// but it's a valid cursor position.
    pub(crate) fn is_none(&self) -> bool {
        *self == Mask::None
    }

    /// left to right editing
    #[inline]
    pub(crate) fn is_ltor(&self) -> bool {
        match self {
            Mask::Digit0(d) => d.is_ltor(),
            Mask::Digit(d) => d.is_ltor(),
            Mask::Numeric(d) => d.is_ltor(),
            Mask::GroupingSep => false,
            Mask::Sign => false,
            Mask::Plus => false,
            Mask::DecimalSep => true,
            Mask::Hex0 => true,
            Mask::Hex => true,
            Mask::Oct0 => true,
            Mask::Oct => true,
            Mask::Dec0 => true,
            Mask::Dec => true,
            Mask::Letter => true,
            Mask::LetterOrDigit => true,
            Mask::LetterDigitSpace => true,
            Mask::AnyChar => true,
            Mask::Separator(_) => true,
            Mask::None => false,
        }
    }

    /// right to left editing
    #[inline]
    pub(crate) fn is_rtol(&self) -> bool {
        match self {
            Mask::Digit0(d) => d.is_rtol(),
            Mask::Digit(d) => d.is_rtol(),
            Mask::Numeric(d) => d.is_rtol(),
            Mask::GroupingSep => true,
            Mask::Sign => true,
            Mask::Plus => true,
            Mask::DecimalSep => false,
            Mask::Hex0 => false,
            Mask::Hex => false,
            Mask::Oct0 => false,
            Mask::Oct => false,
            Mask::Dec0 => false,
            Mask::Dec => false,
            Mask::Letter => false,
            Mask::LetterOrDigit => false,
            Mask::LetterDigitSpace => false,
            Mask::AnyChar => false,
            Mask::Separator(_) => false,
            Mask::None => false,
        }
    }

    /// is a number mask
    #[inline]
    pub(crate) fn is_number(&self) -> bool {
        match self {
            Mask::Digit0(_)
            | Mask::Digit(_)
            | Mask::Numeric(_)
            | Mask::DecimalSep
            | Mask::GroupingSep
            | Mask::Sign
            | Mask::Plus => true,
            Mask::None => false,
            _ => false,
        }
    }

    /// is a separator
    #[inline]
    pub(crate) fn is_separator(&self) -> bool {
        match self {
            Mask::Separator(_) => true,
            Mask::None => false,
            _ => false,
        }
    }

    #[inline]
    pub(crate) fn is_fraction(&self) -> bool {
        match self {
            Mask::Digit0(d) | Mask::Digit(d) | Mask::Numeric(d) => d.is_ltor(),
            Mask::None => false,
            _ => false,
        }
    }

    /// which mask-types are put together.
    #[inline]
    pub(crate) fn sub_section(&self) -> u8 {
        match self {
            Mask::Digit0(_) => 0,
            Mask::Digit(_) => 0,
            Mask::Numeric(_) => 0,
            Mask::GroupingSep => 0,

            Mask::Sign => 1,

            Mask::Plus => 2,

            Mask::DecimalSep => 3,

            Mask::Hex0 => 4,
            Mask::Hex => 4,

            Mask::Oct0 => 5,
            Mask::Oct => 5,

            Mask::Dec0 => 6,
            Mask::Dec => 6,

            Mask::Letter => 7,
            Mask::LetterOrDigit => 8,
            Mask::LetterDigitSpace => 9,
            Mask::AnyChar => 10,

            Mask::Separator(_) => 11,

            Mask::None => 12,
        }
    }

    /// which mask-types constitute a number/section
    #[inline]
    pub(crate) fn section(&self) -> u8 {
        match self {
            Mask::Digit0(_) => 0,
            Mask::Digit(_) => 0,
            Mask::Numeric(_) => 0,
            Mask::GroupingSep => 0,
            Mask::Sign => 0,
            Mask::Plus => 0,
            Mask::DecimalSep => 0,

            Mask::Hex0 => 1,
            Mask::Hex => 1,
            Mask::Oct0 => 1,
            Mask::Oct => 1,
            Mask::Dec0 => 1,
            Mask::Dec => 1,
            Mask::Letter => 1,
            Mask::LetterOrDigit => 1,
            Mask::LetterDigitSpace => 1,
            Mask::AnyChar => 1,

            Mask::Separator(_) => 2,
            Mask::None => 3,
        }
    }

    /// mask should overwrite instead of insert
    #[inline]
    pub(crate) fn can_overwrite_fraction(&self, c: &str) -> bool {
        match self {
            Mask::Digit0(_) => c == "0",
            Mask::Digit(_) | Mask::Numeric(_) => c == " ",
            Mask::DecimalSep => false,
            Mask::GroupingSep => false,
            Mask::Sign => false,
            Mask::Plus => false,
            Mask::Hex0 => false,
            Mask::Hex => false,
            Mask::Oct0 => false,
            Mask::Oct => false,
            Mask::Dec0 => false,
            Mask::Dec => false,
            Mask::Letter => false,
            Mask::LetterOrDigit => false,
            Mask::LetterDigitSpace => false,
            Mask::AnyChar => false,
            Mask::Separator(_) => false,
            Mask::None => false,
        }
    }

    /// mask should overwrite instead of insert
    #[inline]
    pub(crate) fn can_overwrite(&self, c: &str) -> bool {
        match self {
            Mask::Digit0(_) | Mask::Digit(_) | Mask::Numeric(_) => false,
            Mask::DecimalSep => "." == c,
            Mask::GroupingSep => false,
            Mask::Sign => "-" == c || " " == c,
            Mask::Plus => "-" == c || "+" == c || " " == c,
            Mask::Hex0 => c == "0",
            Mask::Hex => false,
            Mask::Oct0 => c == "0",
            Mask::Oct => false,
            Mask::Dec0 => c == "0",
            Mask::Dec => false,
            Mask::Letter => false,
            Mask::LetterOrDigit => false,
            Mask::LetterDigitSpace => false,
            Mask::AnyChar => false,
            Mask::Separator(sep) => sep.as_ref() == c,
            Mask::None => false,
        }
    }

    /// char can be dropped from the text and it's ok.
    #[inline]
    pub(crate) fn can_drop(&self, c: &str) -> bool {
        match self {
            Mask::Digit0(_) => c == "0",
            Mask::Digit(_) => c == " ",
            Mask::Numeric(_) => c == " ",
            Mask::DecimalSep => false,
            Mask::Sign => false,
            Mask::Plus => false,
            Mask::GroupingSep => true,
            Mask::Hex0 => c == "0",
            Mask::Hex => c == " ",
            Mask::Oct0 => c == "0",
            Mask::Oct => c == " ",
            Mask::Dec0 => c == "0",
            Mask::Dec => c == " ",
            Mask::Letter => c == " ",
            Mask::LetterOrDigit => c == " ",
            Mask::LetterDigitSpace => c == " ",
            Mask::AnyChar => c == " ",
            Mask::Separator(_sep) => false,
            Mask::None => false,
        }
    }

    /// default char for this mask.
    #[inline]
    pub(crate) fn edit_value(&self) -> &str {
        match self {
            Mask::Digit0(_) => "0",
            Mask::Digit(_) => " ",
            Mask::Numeric(_) => " ",
            Mask::DecimalSep => ".",
            Mask::GroupingSep => " ", // don't show. reformat fills it in if necessary.
            Mask::Sign => " ",
            Mask::Plus => "+",
            Mask::Hex0 => "0",
            Mask::Hex => " ",
            Mask::Oct0 => "0",
            Mask::Oct => " ",
            Mask::Dec0 => "0",
            Mask::Dec => " ",
            Mask::Letter => " ",
            Mask::LetterOrDigit => " ",
            Mask::LetterDigitSpace => " ",
            Mask::AnyChar => " ",
            Mask::Separator(g) => g.as_ref(),
            Mask::None => "",
        }
    }
}

impl Default for MaskToken {
    fn default() -> Self {
        Self {
            sec_id: Default::default(),
            sec_start: Default::default(),
            sec_end: Default::default(),
            sub_id: Default::default(),
            sub_start: Default::default(),
            sub_end: Default::default(),
            peek_left: Default::default(),
            right: Default::default(),
            edit: Default::default(),
            non_exhaustive: NonExhaustive,
        }
    }
}

impl Debug for MaskToken {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Mask sec.{}.{}  {}..{}  {:?} | {:?}",
            self.sec_id, self.sub_id, self.sub_start, self.sub_end, self.peek_left, self.right
        )
    }
}

impl MaskToken {
    /// Builds a new MaskToken.
    ///
    /// Doesn't set the start/end values and peek_left.
    /// You can use [MaskToken::build_mask] to finish
    /// building a correct Vec<MaskToken>.
    pub fn new(sec_id: u16, sub_id: u16, right: Mask) -> MaskToken {
        let edit = Box::from(right.edit_value());
        Self {
            sec_id,
            sec_start: 0,
            sec_end: 0,
            sub_id,
            sub_start: 0,
            sub_end: 0,
            peek_left: Default::default(),
            right,
            edit,
            non_exhaustive: NonExhaustive,
        }
    }

    /// Fills in the section start/end values,
    /// sets a valid peek_left and adds the final
    /// None if it doesn't exist in the mask.
    ///
    /// __Caution__
    ///
    /// Non-continuous runs with the same section-id are invalid
    /// but only checked for debug builds. The same for subsection-ids.
    pub fn build_mask(mut mask: Vec<MaskToken>) -> Vec<MaskToken> {
        if mask.is_empty() {
            mask.push(MaskToken::new(0, 0, Mask::None));
        }
        if let Some(last) = mask.last()
            && last.right != Mask::None
        {
            mask.push(MaskToken::new(u16::MAX, u16::MAX, Mask::None));
        }

        #[cfg(debug_assertions)]
        let mut sections = HashSet::new();
        #[cfg(debug_assertions)]
        let mut subsections = HashSet::new();

        let mut sec_id = mask[0].sec_id;
        let mut sub_id = mask[0].sub_id;
        let mut sec_start = 0u32;
        let mut sub_start = 0u32;

        for idx in 0..mask.len() {
            dbg!(&mask[idx]);
            if idx == 0 {
                mask[idx].peek_left = Mask::None;
            } else {
                mask[idx].peek_left = mask[idx - 1].right.clone();
            }
            if matches!(mask[idx].right, Mask::Separator(_))
                || sub_id != mask[idx].sub_id
                || sec_id != mask[idx].sec_id
            {
                for jdx in sub_start as usize..idx {
                    mask[jdx].sub_start = sub_start;
                    mask[jdx].sub_end = idx as upos_type;
                }
                #[cfg(debug_assertions)]
                {
                    debug_assert!(!subsections.contains(&(mask[idx].sec_id, mask[idx].sub_id)));
                    subsections.insert((mask[idx].sec_id, mask[idx].sub_id));
                }
                sub_id = mask[idx].sub_id;
                sub_start = idx as upos_type;
            }
            if matches!(mask[idx].right, Mask::Separator(_)) || sec_id != mask[idx].sec_id {
                for jdx in sec_start as usize..idx {
                    mask[jdx].sec_start = sec_start;
                    mask[jdx].sec_end = idx as upos_type;
                }
                #[cfg(debug_assertions)]
                {
                    debug_assert!(!sections.contains(&mask[idx].sec_id));
                    sections.insert(mask[idx].sec_id);
                }
                sec_id = mask[idx].sec_id;
                sec_start = idx as upos_type;
            }
        }

        let len = mask.len();
        for jdx in sub_start as usize..len {
            mask[jdx].sub_start = sub_start;
            mask[jdx].sub_end = (len - 1) as upos_type;
        }
        for jdx in sec_start as usize..len {
            mask[jdx].sec_start = sec_start;
            mask[jdx].sec_end = (len - 1) as upos_type;
        }

        mask
    }

    /// is somewhere in the integer part of a number.
    #[inline]
    pub(crate) fn is_integer_part(&self) -> bool {
        self.peek_left.is_rtol() || self.peek_left.is_none() && self.right.is_rtol()
    }

    /// Create a string with the default edit mask.
    pub(crate) fn empty_section(mask: &[MaskToken]) -> String {
        let mut buf = String::new();
        for m in mask {
            buf.push_str(&m.edit);
        }
        buf
    }
}
