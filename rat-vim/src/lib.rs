#![doc = include_str!("../readme.md")]

use crate::error::VimError;
use crate::handle::*;
use log::debug;
use rat_widget::text::HasScreenCursor;
pub(crate) use rat_widget::text::{TextPosition, upos_type};
use rat_widget::textarea::TextAreaState;
use std::mem;
use std::time::{Duration, SystemTime};
use vim_data::*;

pub mod error;
mod handle;
mod parser;
mod sync_styles;
pub mod vi_status;

/// Display style for '/' matches.
/// Reserved styles: `0x1_0000_0100..=0x1_0000_01FF`
pub const STYLE_MATCHES: usize = 0x1_0000_0100;
/// Display style for 'f' and 't' matches.
/// Reserved styles: `0x1_0000_0100..=0x1_0000_01FF`
pub const STYLE_FIND: usize = 0x1_0000_0101;
/// Display style for visual selection
/// Same as [rat_widget::text::STYLE_SELECT].
pub const STYLE_VISUAL: usize = rat_widget::text::STYLE_SELECT;
/// Display style for extra insertion.
/// Reserved styles: `0x1_0000_0100..=0x1_0000_01FF`
pub const STYLE_INSERT: usize = 0x1_0000_0102;

/// Display styles for marks.
pub const STYLE_MARK_A: usize = 0x1_0000_0200;
/// Display styles for marks.
pub const STYLE_MARK_Z: usize = 0x1_0000_021A;

/// Any of the cmd_xxx values changed.
pub const META_CMD: u32 = 0x0000_0001;
pub const META_MODE: u32 = 0x0000_0002;
pub const META_MATCHES: u32 = 0x0000_0004;
pub const META_FINDS: u32 = 0x0000_0008;
pub const META_MARKS: u32 = 0x0000_0010;
pub const META_VISUAL: u32 = 0x0000_0020;
pub const META_INSERT: u32 = 0x0000_0040;
pub const META_YANK: u32 = 0x0000_0080;

/// State for the VI editing mode.
#[derive(Debug, Default)]
pub struct VI {
    /// VI  mode
    pub mode: Mode,

    /// Record metadata changes. Bitmap.
    pub meta_change: u32,

    /// Current command as a string.
    pub cmd_str: String,
    /// Result of the last cmd_str parse, just info.
    pub cmd_parsed: CommandState,
    /// If cmd_parsed is Unknown this will hold the cmd_str.
    pub cmd_unknown: String,
    /// Last executed command. Not used for repeat, just info.
    pub cmd_executed: Vim,
    /// Is there a text change with the last execute cmd.
    pub cmd_text_change: bool,

    /// Last repeatable command.
    pub repeat_cmd: Vim,
    /// Text inserted with the last insert.
    pub insert: Insert,

    /// f and t matches
    pub finds: Finds,
    /// / matches
    pub matches: Matches,
    /// text marks
    pub marks: Marks,
    /// visual selection
    pub visual: Visual,
    /// yank data
    pub yank: Yank,

    /// Position for a screen cursor to show editing/cmd input.
    pub scr_cursor: Option<(u16, u16)>,

    /// Vec of temp strings.
    pub tmp: Tmp,

    /// Timers collected
    pub timers: Vec<(&'static str, Duration)>,
}

impl HasScreenCursor for VI {
    /// The vi-status line can show the cursor during cmd
    /// edits.
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        self.scr_cursor
    }
}

impl VI {
    /// Clear.
    pub fn clear(&mut self) {
        self.mode = Mode::Normal;
        self.meta_change = 0;
        self.cmd_str.clear();
        self.cmd_unknown.clear();
        self.cmd_parsed = CommandState::None;
        self.cmd_executed = Vim::None;
        self.repeat_cmd = Vim::None;
        self.insert.clear();
        self.finds.clear();
        self.matches.clear();
        self.marks.clear();
        self.visual.clear();
        self.yank.clear();
    }

    /// Reinstates an unknown cmd.
    ///
    /// This is an extension point that lets you edit commands
    /// only known to your application. After handling an event
    /// check for `cmd_parsed == Unknown` and try to parse
    /// cmd_unknown yourself. If you like it, reinstate it as
    /// valid cmd with this function.
    #[inline]
    pub fn retry_unknown(&mut self) {
        mem::swap(&mut self.cmd_str, &mut self.cmd_unknown);
    }

    /// Execute a Vim command.
    ///
    /// Other results are accessible with `VI::cmd_*` flags.
    pub fn execute(&mut self, cmd: Vim, state: &mut TextAreaState) -> Result<bool, VimError> {
        use crate::parser::Completeness::Completed;
        match self.mode {
            Mode::Normal => execute_normal(cmd, Completed, state, self),
            Mode::Insert => execute_insert(cmd, state, self),
            Mode::Visual => execute_visual(cmd, Completed, state, self),
        }
    }
}

impl VI {
    #[inline]
    pub(crate) fn set_timer(&mut self) {
        self.tmp.tmp_timer.push(SystemTime::now());
    }

    pub(crate) fn timing(&mut self, name: &'static str) {
        if let Some(timer) = self.tmp.tmp_timer.pop() {
            let d = timer.elapsed().unwrap_or_default();
            debug!("T {} = {:?}", name, d);
            self.timers.push((name, d));
        }
    }

    /// Set the last executed Vim cmd.
    #[inline]
    pub(crate) fn set_last_exec(&mut self, new: Vim) {
        let cmd = mem::replace(&mut self.cmd_executed, new);
        self.free_cmd_vim(cmd);
    }

    /// Move out the current cmd, either set_cmd() or reclaim_cmd() after use.
    #[inline]
    pub(crate) fn take_cmd_str(&mut self) -> String {
        let tmp_str = self.tmp.alloc_str();
        mem::replace(&mut self.cmd_str, tmp_str)
    }

    /// Set as active cmd, can be edited.
    #[inline]
    pub(crate) fn set_cmd_str(&mut self, cmd: String) {
        self.meta_change |= META_CMD;
        let tmp_str = mem::replace(&mut self.cmd_str, cmd);
        self.tmp.free_str(tmp_str);
    }

    /// Free the cmd String and reuse the buffer.
    #[inline]
    pub(crate) fn free_cmd_str(&mut self, tmp: String) {
        self.meta_change |= META_CMD;
        self.tmp.free_str(tmp);
    }

    /// Set an unknown cmd_str.
    #[inline]
    pub(crate) fn set_cmd_unknown(&mut self, new: String) {
        self.meta_change |= META_CMD;
        let cmd = mem::replace(&mut self.cmd_unknown, new);
        self.tmp.free_str(cmd);
    }

    #[inline]
    pub(crate) fn free_cmd_vim(&mut self, cmd: Vim) {
        match cmd {
            Vim::String(s)
            | Vim::Change(_, _, Motion::SearchForward(s) | Motion::SearchBack(s))
            | Vim::Delete(_, _, Motion::SearchForward(s) | Motion::SearchBack(s))
            | Vim::Move(_, Motion::SearchForward(s) | Motion::SearchBack(s))
            | Vim::Yank(_, _, Motion::SearchForward(s) | Motion::SearchBack(s)) => {
                self.tmp.free_str(s);
            }
            _ => {}
        }
    }
}

pub mod vim_data {
    //!
    //! Structs for VI.
    //!

    use crate::parser::{Completeness, ParseResult};
    use rat_widget::text::{TextPosition, TextRange, upos_type};
    use std::ops::Range;
    use std::time::SystemTime;

    /// Vi command.
    ///
    /// * The u32 is a multiplier for the command.
    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub enum Vim {
        #[default]
        None,

        Append(u32),
        AppendLine(u32),
        Change(u32, Register, Motion),
        Char(char),
        Dedent(u32),
        Delete(u32, Register, Motion),
        History(u32, History),
        Indent(u32),
        Insert(u32),
        JoinLines(u32),
        Mark(Mark),
        Move(u32, Motion),
        Paste(u32, Register, PastePos, PasteOpt),
        PrependLine(u32),
        Redo(u32),
        Repeat(u32),
        Replace(u32, char),
        Scroll(u32, Scrolling),
        String(String),
        Undo(u32),
        Visual(VisualSelect),
        VisualSwapDiagonal,
        VisualSwapLead,
        Yank(u32, Register, Motion),
    }

    impl Vim {
        #[inline(always)]
        pub(crate) fn completed(self) -> Result<Option<(Vim, Completeness)>, ParseResult> {
            Ok(Some((self, Completeness::Completed)))
        }

        #[inline(always)]
        pub(crate) fn preliminary(self) -> Result<Option<(Vim, Completeness)>, ParseResult> {
            Ok(Some((self, Completeness::Preliminary)))
        }

        #[inline(always)]
        pub(crate) fn completed_with(
            self,
            completeness: Completeness,
        ) -> Result<Option<(Vim, Completeness)>, ParseResult> {
            Ok(Some((self, completeness)))
        }
    }

    #[derive(Debug, Default)]
    pub struct Insert {
        pub insert_text: String,
    }

    impl Insert {
        pub fn clear(&mut self) {
            self.insert_text.clear();
        }
    }

    /// Data for `f` and `t`.
    #[derive(Debug)]
    pub struct Finds {
        /// Find or Till
        pub find: Find,
        /// Search term.
        pub term: Option<char>,
        /// Valid for this row.
        pub row: upos_type,
        /// Search direction.
        pub dir: Direction,
        /// Last selected idx.
        pub idx: Option<usize>,
        /// List of matching char-ranges
        pub list: Vec<(Range<usize>, usize)>,
        /// Sync textarea.
        pub sync: Synchronize,
    }

    impl Default for Finds {
        fn default() -> Self {
            Self {
                find: Default::default(),
                term: Default::default(),
                row: Default::default(),
                dir: Default::default(),
                idx: Default::default(),
                list: Vec::with_capacity(8),
                sync: Default::default(),
            }
        }
    }

    impl Finds {
        pub fn clear(&mut self) {
            self.sync = Synchronize::ToTextArea;
            self.find = Default::default();
            self.term = Default::default();
            self.row = Default::default();
            self.dir = Default::default();
            self.idx = Default::default();
            self.list.clear();
        }
    }

    /// Search matches
    #[derive(Debug)]
    pub struct Matches {
        /// Search term
        pub term: Option<String>,
        /// Direction
        pub dir: Direction,
        /// Search occurs with each character input.
        /// Unless confirmed with Enter it is a preview.
        pub preview: bool,
        /// Last selected idx.
        pub idx: Option<usize>,
        /// List of matching text ranges.
        pub list: Vec<(Range<usize>, usize)>,
        /// Sync
        pub sync: Synchronize,
    }

    impl Default for Matches {
        fn default() -> Self {
            Self {
                term: Default::default(),
                dir: Default::default(),
                preview: Default::default(),
                idx: Default::default(),
                list: Vec::with_capacity(8),
                sync: Default::default(),
            }
        }
    }

    impl Matches {
        pub fn clear(&mut self) {
            self.sync = Synchronize::ToTextArea;
            self.term = Default::default();
            self.dir = Default::default();
            self.preview = Default::default();
            self.idx = Default::default();
            self.list.clear();
        }
    }

    /// Visual selection
    #[derive(Debug)]
    pub struct Visual {
        /// regular or block selection
        pub mode: VisualSelect,
        /// mouse drag start position
        pub drag_start: Option<TextPosition>,
        /// start position
        pub anchor: TextPosition,
        /// end position
        pub lead: TextPosition,
        /// List of ranges that match anchor/lead.
        /// Built according to visual selection mode.
        pub list: Vec<(Range<usize>, usize)>,
        /// last start position
        pub last_anchor: TextPosition,
        /// end position
        pub last_lead: TextPosition,
        /// sync textarea.
        pub sync: Synchronize,
    }

    impl Default for Visual {
        fn default() -> Self {
            Self {
                mode: Default::default(),
                drag_start: Default::default(),
                anchor: Default::default(),
                lead: Default::default(),
                list: Vec::with_capacity(128),
                last_anchor: Default::default(),
                last_lead: Default::default(),
                sync: Default::default(),
            }
        }
    }

    impl Visual {
        pub fn clear(&mut self) {
            self.sync = Synchronize::ToTextArea;
            self.drag_start = Default::default();
            self.mode = Default::default();
            self.last_anchor = self.anchor;
            self.last_lead = self.lead;
            self.anchor = Default::default();
            self.lead = Default::default();
            self.list.clear();
        }
    }

    /// Yank data.
    ///
    /// The Vec's only contain more than one string
    /// if the origin was a visual block. The strings can include
    /// line-breaks.
    #[derive(Debug, Default)]
    pub struct Yank {
        /// Named register.
        pub named: [Vec<String>; 26],
        /// Numbered Yank/Delete registers.
        /// 0 is the last yank.
        /// 1 to 9 are the last deletes.
        pub numbered: [Vec<String>; 10],
        /// Current file-name.
        pub file: String,
        // note: default depends on op. yank is numbered[0], delete is numbered[1].
        // note: no small deletes, just deletes.
    }

    impl Yank {
        pub fn clear(&mut self) {
            for v in &mut self.named {
                v.clear();
            }
            for v in &mut self.numbered {
                v.clear();
            }
        }
    }

    /// Mark_ data
    #[derive(Debug)]
    pub struct Marks {
        /// a-z marks
        pub list: [Option<Range<usize>>; 26],

        /// last insert position
        pub insert: Option<TextPosition>,
        /// last change
        pub change: Vec<(TextRange)>,
        /// index into changes.
        pub change_idx: Option<usize>,
        /// last jump
        pub jump: Vec<TextPosition>,
        /// index into jumps.
        pub jump_idx: Option<usize>,

        /// sync
        pub sync: Synchronize,
    }

    impl Marks {
        pub fn clear(&mut self) {
            for v in &mut self.list {
                *v = None;
            }
            self.insert = None;
            self.change.clear();
            self.change_idx = None;
            self.jump.clear();
            self.jump_idx = None;
            self.sync = Synchronize::ToTextArea;
        }
    }

    impl Default for Marks {
        fn default() -> Self {
            Self {
                list: Default::default(),
                insert: Default::default(),
                change: Vec::with_capacity(16),
                change_idx: Default::default(),
                jump: Vec::with_capacity(32),
                jump_idx: Default::default(),
                sync: Default::default(),
            }
        }
    }

    #[derive(Debug)]
    pub struct Tmp {
        /// Reservoir of String's.
        pub tmp_str: Vec<String>,
        /// Vec for styles.
        pub tmp_style: Vec<(Range<usize>, usize)>,
        /// Timer
        pub tmp_timer: Vec<SystemTime>,
    }

    impl Default for Tmp {
        fn default() -> Self {
            Self {
                tmp_str: vec![String::with_capacity(32); 4],
                tmp_style: Default::default(),
                tmp_timer: Default::default(),
            }
        }
    }

    impl Tmp {
        /// Get a tmp string.
        #[inline]
        pub(crate) fn alloc_str(&mut self) -> String {
            self.tmp_str.pop().unwrap_or_else(String::new)
        }

        /// Free a tmp string.
        #[inline]
        pub(crate) fn free_str(&mut self, mut tmp: String) {
            if tmp.capacity() > 0 {
                tmp.clear();
                self.tmp_str.push(tmp);
            }
        }
    }

    /// Vi scrolling commands.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Scrolling {
        Up,
        Down,
        PageUp,
        PageDown,
        MiddleOfScreen,
        TopOfScreen,
        BottomOfScreen,
    }

    /// Vi motions.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Motion {
        Left,
        Right,
        Up,
        Down,

        HalfPageUp,
        HalfPageDown,

        ToTopOfScreen,
        ToMiddleOfScreen,
        ToBottomOfScreen,

        ToCol,
        ToLine,
        ToLinePercent,
        ToMatchingBrace,
        ToMark(Mark, MarkOpt),

        StartOfFile,
        EndOfFile,

        NextWordStart,
        PrevWordStart,
        NextWordEnd,
        PrevWordEnd,
        NextWORDStart,
        PrevWORDStart,
        NextWORDEnd,
        PrevWORDEnd,
        StartOfLine,
        EndOfLine,
        StartOfLineText,
        EndOfLineText,
        PrevSentence,
        NextSentence,
        PrevParagraph,
        NextParagraph,

        FullLine,

        FindForward(char),
        FindBack(char),
        FindTillForward(char),
        FindTillBack(char),
        FindRepeatNext,
        FindRepeatPrev,

        SearchWordForward,
        SearchWordBackward,
        SearchForward(String),
        SearchBack(String),
        SearchRepeatNext,
        SearchRepeatPrev,

        Word(TxtObj),
        WORD(TxtObj),
        Sentence(TxtObj),
        Paragraph(TxtObj),
        Bracket(TxtObj),
        Parenthesis(TxtObj),
        Angled(TxtObj),
        Tagged(TxtObj),
        Brace(TxtObj),
        Quoted(char, TxtObj),

        Visual,
    }

    /// Mark qualifier
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum MarkOpt {
        /// Marks a line.
        Line,
        /// Marks an exact position.
        Position,
    }

    /// Text object modifier
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TxtObj {
        // todo: doc
        A,
        I,
    }

    /// Jump history.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum History {
        /// Previous jump position.
        PrevJump,
        /// Next jump position.
        NextJump,
        /// Previous change position.
        PrevChange,
        /// Next change position.
        NextChange,
    }

    /// Marks.
    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub enum Mark {
        /// Named mark.
        Char(char),
        /// Last insert pos.
        Insert,
        /// Last visual anchor.
        VisualAnchor,
        /// Last visual lead.
        VisualLead,
        /// Full change range.
        Change,
        /// Last jump.
        Jump,
    }

    /// Register for Yank (and Delete).
    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub enum Register {
        /// Yank to nowhere
        Sink,
        /// Default register
        Default,
        /// a-z
        Named(char),
        /// a-z, but append text.
        Append(char),
        /// 0-9. used as Yank/Delete history.
        Numbered(u8),
        /// use clipboard
        Clipboard,
        /// last match. read-only.
        Match,
        /// last insert text. read-only.
        Insert,
        /// filename. read-only
        File,
        /// last cmd. read-only
        Cmd,
    }

    /// VI mode.
    #[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
    pub enum Mode {
        /// Normal, command mode.
        #[default]
        Normal,
        /// Insert mode.
        Insert,
        /// Visual select mode.
        Visual,
    }

    /// Status of the last parse.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum CommandState {
        #[default]
        None,
        /// Command has been executed, `cmd_str` is cleared.
        Execute,
        /// Command has been partially executed, `cmd_str` is
        /// still active. Used for preview of '/' search results
        /// while still editing the search term.
        Preliminary,
        /// Command parsed and there is a prefix match, but is
        /// still incomplete.
        Incomplete,
        /// Command parsed and is unknown.
        Unknown,
    }

    /// Options for Paste.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum PasteOpt {
        #[default]
        None,
        /// Auto-indent the paste.
        Indent,
        /// Put the cursor at the end of the paste.
        CursorAtEnd,
    }

    /// Where to paste things.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum PastePos {
        /// Paste before the character at the block-cursor.
        /// Paste at the caret position.
        BeforeChar,
        /// Paste after the character at the block-cursor.
        /// Paste at the next caret position, after the char to the right.
        #[default]
        AfterChar,
    }

    /// Find mode.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum Find {
        /// Not active.
        #[default]
        None,
        /// Find
        Find,
        /// Till
        Till,
    }

    /// Search direction.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum Direction {
        #[default]
        /// Search forward.
        Forward,
        /// Search backward.
        Backward,
    }

    impl Direction {
        /// You can combine a forward search with a backward move
        /// in the search results, or go backwards through a backward search.
        ///
        /// As the results of a search and find are always stored by
        /// ascending text-position this gives you the fundamental direction.
        pub fn mul(self, d: Direction) -> Direction {
            match (self, d) {
                (Direction::Forward, Direction::Forward) => Direction::Forward,
                (Direction::Forward, Direction::Backward) => Direction::Backward,
                (Direction::Backward, Direction::Forward) => Direction::Backward,
                (Direction::Backward, Direction::Backward) => Direction::Forward,
            }
        }
    }

    /// Visual selection
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub enum VisualSelect {
        /// Visual selection not active.
        #[default]
        None,
        /// Characterwise ranges.
        Chars,
        /// Always select full lines.
        Lines,
        /// Select a rectangular block.
        Block,
    }

    /// Flag to sync any ranges with TextArea styles.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum Synchronize {
        #[default]
        None,
        /// Copy text-ranges for find, match and visual selection
        /// to the TextAreaState.
        ToTextArea,
        /// Copy text-ranges for find, match and visual selection
        /// back from the TextAreaState.
        FromTextArea,
    }
}

pub mod event {
    use rat_widget::event::{ConsumedEvent, Outcome};

    /// Result of event handling.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum VimOutcome {
        /// The given event has not been used at all.
        Continue,
        /// A command has been successfully executed, there
        /// were no noteworthy changes.
        Unchanged,
        /// A command has been parsed, but it was invalid.
        /// Some VI state may have changed, so treat it as `Changed`.
        Invalid,
        /// A command has been parsed, but the result was inconclusive.
        /// Some VI state may have changed, so treat it as `Changed`.
        Incomplete,
        /// The event has been recognized and there is some change
        /// due to it. A Vim command has been successfully executed,
        /// but there were no text changes.
        Changed,
        /// A vim command has been successfully executed, and there
        /// were text changes.
        TextChanged,
    }

    impl ConsumedEvent for VimOutcome {
        fn is_consumed(&self) -> bool {
            *self != VimOutcome::Continue
        }
    }

    impl From<Outcome> for VimOutcome {
        fn from(value: Outcome) -> Self {
            match value {
                Outcome::Continue => VimOutcome::Continue,
                Outcome::Unchanged => VimOutcome::Unchanged,
                Outcome::Changed => VimOutcome::Changed,
            }
        }
    }

    impl From<VimOutcome> for Outcome {
        fn from(value: VimOutcome) -> Self {
            match value {
                VimOutcome::Continue => Outcome::Continue,
                VimOutcome::Unchanged => Outcome::Unchanged,
                VimOutcome::Invalid => Outcome::Changed,
                VimOutcome::Incomplete => Outcome::Changed,
                VimOutcome::Changed => Outcome::Changed,
                VimOutcome::TextChanged => Outcome::Changed,
            }
        }
    }
}
