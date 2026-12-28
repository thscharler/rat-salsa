#![doc = include_str!("../readme.md")]

use rat_widget::text::HasScreenCursor;
pub(crate) use rat_widget::text::{TextPosition, upos_type};
use rat_widget::textarea::TextAreaState;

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

/// State for the VI editing mode.
#[derive(Debug)]
pub struct VI {
    /// VI  mode
    pub mode: vim_data::Mode,

    /// Current command as a string.
    pub cmd_str: String,
    /// Result of the last cmd_str parse, just info.
    pub cmd_parsed: vim_data::CommandState,
    /// Last executed command. Not used for repeat, just info.
    pub cmd_executed: vim_data::Vim,

    /// Last repeatable command.
    pub repeat_cmd: vim_data::Vim,
    /// Text inserted with the last insert.
    pub repeat_insert_text: String,

    /// f and t matches
    pub finds: vim_data::Finds,
    /// / matches
    pub matches: vim_data::Matches,
    /// text marks
    pub marks: vim_data::Marks,
    /// extra insert points
    pub insert: vim_data::Insert,
    /// visual selection
    pub visual: vim_data::Visual,
    /// yank data
    pub yank: vim_data::Yank,

    /// page-len for ctrl-d/u
    pub page: (u32, u32),

    /// Position for a screen cursor to show editing/cmd input.
    pub scr_cursor: Option<(u16, u16)>,

    /// Vec of temp strings.
    pub tmp: Vec<String>,
}

impl Default for VI {
    fn default() -> Self {
        Self {
            mode: Default::default(),
            cmd_str: Default::default(),
            cmd_parsed: Default::default(),
            cmd_executed: Default::default(),
            repeat_cmd: Default::default(),
            repeat_insert_text: Default::default(),
            finds: Default::default(),
            matches: Default::default(),
            marks: Default::default(),
            insert: Default::default(),
            visual: Default::default(),
            yank: Default::default(),
            page: Default::default(),
            scr_cursor: Default::default(),
            tmp: vec![String::with_capacity(32); 4],
        }
    }
}

impl HasScreenCursor for VI {
    fn screen_cursor(&self) -> Option<(u16, u16)> {
        self.scr_cursor
    }
}

impl VI {
    /// Clear.
    pub fn clear(&mut self) {
        self.mode = vim_data::Mode::Normal;
        self.cmd_str.clear();
        self.cmd_parsed = vim_data::CommandState::None;
        self.cmd_executed = vim_data::Vim::None;
        self.repeat_cmd = vim_data::Vim::None;
        self.repeat_insert_text.clear();
        self.finds.clear();
        self.matches.clear();
        self.marks.clear();
        self.insert.clear();
        self.visual.clear();
        self.yank.clear();
    }

    /// After updating the text in the TextArea, you may want
    /// to sync VI state to visual ranges in the TextArea.
    pub fn sync(&mut self, state: &mut TextAreaState) {
        self.finds.sync = vim_data::SyncRanges::ToTextArea;
        self.matches.sync = vim_data::SyncRanges::ToTextArea;
        self.marks.sync = vim_data::SyncRanges::ToTextArea;
        self.visual.sync = vim_data::SyncRanges::ToTextArea;
        sync_styles::sync_styles(state, self);
    }
}

impl VI {
    /// Set the last executed Vim cmd.
    #[inline]
    pub(crate) fn set_last_exec(&mut self, new: vim_data::Vim) {
        let cmd = std::mem::replace(&mut self.cmd_executed, new);
        self.free_cmd_vim(cmd);
    }
}

impl VI {
    /// Move out the current cmd, either set_cmd() or reclaim_cmd() after use.
    #[inline]
    pub(crate) fn take_cmd_str(&mut self) -> String {
        let tmp_str = self.alloc_tmp();
        std::mem::replace(&mut self.cmd_str, tmp_str)
    }

    /// Set as active cmd, can be edited.
    #[inline]
    pub(crate) fn set_cmd_str(&mut self, cmd: String) {
        let tmp_str = std::mem::replace(&mut self.cmd_str, cmd);
        self.free_tmp(tmp_str);
    }

    /// Free the cmd String and reuse the buffer.
    #[inline]
    pub(crate) fn free_cmd_str(&mut self, tmp: String) {
        self.free_tmp(tmp);
    }

    #[inline]
    pub(crate) fn free_cmd_vim(&mut self, cmd: vim_data::Vim) {
        match cmd {
            vim_data::Vim::String(s)
            | vim_data::Vim::Change(
                _,
                vim_data::Motion::SearchForward(s) | vim_data::Motion::SearchBack(s),
            )
            | vim_data::Vim::Delete(
                _,
                _,
                vim_data::Motion::SearchForward(s) | vim_data::Motion::SearchBack(s),
            )
            | vim_data::Vim::Move(
                _,
                vim_data::Motion::SearchForward(s) | vim_data::Motion::SearchBack(s),
            )
            | vim_data::Vim::Yank(
                _,
                _,
                vim_data::Motion::SearchForward(s) | vim_data::Motion::SearchBack(s),
            ) => {
                self.free_tmp(s);
            }
            _ => {}
        }
    }
}

impl VI {
    /// Get a tmp string.
    #[inline]
    pub(crate) fn alloc_tmp(&mut self) -> String {
        self.tmp.pop().unwrap_or_else(String::new)
    }

    /// Free a tmp string.
    #[inline]
    pub(crate) fn free_tmp(&mut self, mut tmp: String) {
        if tmp.capacity() > 0 {
            tmp.clear();
            self.tmp.push(tmp);
        }
    }
}

pub mod vim_data {
    //!
    //! Structs for VI.
    //!

    use crate::parser::{Completeness, ParseResult};
    use rat_widget::text::{TextPosition, upos_type};
    use std::ops::Range;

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
        /// Sync
        pub sync: SyncRanges,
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
        pub(crate) fn clear(&mut self) {
            self.sync = SyncRanges::ToTextArea;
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
        /// Temporary search. Search occurs with each character input.
        /// Unless confirmed with Enter it is temporary.
        pub tmp: bool,
        /// Last selected idx.
        pub idx: Option<usize>,
        /// List of matching text ranges.
        pub list: Vec<(Range<usize>, usize)>,
        /// Sync
        pub sync: SyncRanges,
    }

    impl Default for Matches {
        fn default() -> Self {
            Self {
                term: Default::default(),
                dir: Default::default(),
                tmp: Default::default(),
                idx: Default::default(),
                list: Vec::with_capacity(8),
                sync: Default::default(),
            }
        }
    }

    impl Matches {
        pub(crate) fn clear(&mut self) {
            self.sync = SyncRanges::ToTextArea;
            self.term = Default::default();
            self.dir = Default::default();
            self.tmp = Default::default();
            self.idx = Default::default();
            self.list.clear();
        }
    }

    /// Insert data
    #[derive(Debug, Default)]
    pub struct Insert {
        /// Extra insertion points. Only used temporarily.
        pub inserts: Vec<(Range<usize>, usize)>,
    }

    impl Insert {
        pub fn clear(&mut self) {
            self.inserts.clear();
        }
    }

    /// Visual selection
    #[derive(Debug)]
    pub struct Visual {
        /// regular or block selection
        pub mode: VSelect,
        /// mouse drag start position
        pub drag_start: Option<TextPosition>,
        /// start position
        pub anchor: TextPosition,
        /// end position
        pub lead: TextPosition,
        /// list of affected ranges
        pub list: Vec<(Range<usize>, usize)>,
        /// sync
        pub sync: SyncRanges,
    }

    impl Default for Visual {
        fn default() -> Self {
            Self {
                mode: Default::default(),
                drag_start: Default::default(),
                anchor: Default::default(),
                lead: Default::default(),
                list: Vec::with_capacity(128),
                sync: Default::default(),
            }
        }
    }

    impl Visual {
        pub(crate) fn clear(&mut self) {
            self.sync = SyncRanges::ToTextArea;
            self.drag_start = Default::default();
            self.mode = Default::default();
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
        pub file: String,
        pub named: [Vec<String>; 26],
        pub numbered: [Vec<String>; 10],
    }

    impl Yank {
        pub fn clear(&mut self) {
            for v in &mut self.named {
                for vv in v {
                    vv.clear();
                }
            }
            for v in &mut self.numbered {
                for vv in v {
                    vv.clear();
                }
            }
        }
    }

    /// Mark_ data
    #[derive(Debug)]
    pub struct Marks {
        /// a-z marks
        pub list: [Option<TextPosition>; 26],

        /// last insert position
        pub insert: Option<TextPosition>,
        /// last visual selection
        pub visual_anchor: Option<TextPosition>,
        /// last visual selection
        pub visual_lead: Option<TextPosition>,
        /// last change
        pub change: Vec<(TextPosition, TextPosition)>,
        pub change_idx: usize,
        /// last jump
        pub jump: Vec<TextPosition>,
        pub jump_idx: usize,

        /// sync
        pub sync: SyncRanges, //todo: not function yet
    }

    impl Marks {
        pub fn clear(&mut self) {
            for v in &mut self.list {
                *v = None;
            }
            self.insert = None;
            self.visual_anchor = None;
            self.visual_lead = None;
            self.change.clear();
            self.change_idx = 0;
            self.jump.clear();
            self.jump_idx = 0;
            self.sync = SyncRanges::ToTextArea;
        }
    }

    impl Default for Marks {
        fn default() -> Self {
            Self {
                list: Default::default(),
                insert: Default::default(),
                visual_anchor: Default::default(),
                visual_lead: Default::default(),
                change: Vec::with_capacity(16),
                change_idx: Default::default(),
                jump: Vec::with_capacity(32),
                jump_idx: Default::default(),
                sync: Default::default(),
            }
        }
    }

    /// Vi command.
    ///
    /// * The u32 is a multiplier for the command.
    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub enum Vim {
        #[default]
        None,
        Invalid,

        Append(u32),
        AppendLine(u32),
        Change(u32, Motion),
        Char(char),
        String(String),
        Dedent(u32),
        Delete(u32, Register, Motion),
        History(u32, History),
        Indent(u32),
        Insert(u32),
        JoinLines(u32),
        Mark(Mark),
        Move(u32, Motion),
        Paste(u32, Register, BlockCursor, PasteOpt),
        PrependLine(u32),
        Redo(u32),
        Repeat(u32),
        Replace(u32, char),
        Scroll(u32, Scrolling),
        Undo(u32),
        Visual(VSelect),
        VisualSwapDiagonal,
        VisualSwapLead,
        Yank(u32, Register, Motion),
    }

    impl Vim {
        #[inline(always)]
        pub(crate) fn completed(self) -> ParseResult<Vim> {
            ParseResult::Break(self, Completeness::Completed)
        }

        #[inline(always)]
        pub(crate) fn preliminary(self) -> ParseResult<Vim> {
            ParseResult::Break(self, Completeness::Preliminary)
        }

        #[inline(always)]
        pub(crate) fn completed_with(self, completeness: Completeness) -> ParseResult<Vim> {
            ParseResult::Break(self, completeness)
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
        Line,
        Position,
    }

    /// Text object modifier
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TxtObj {
        A,
        I,
    }

    /// Jump history.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum History {
        PrevJump,
        NextJump,
        PrevChange,
        NextChange,
    }

    /// Marks
    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub enum Mark {
        Char(char),
        Insert,
        VisualAnchor,
        VisualLead,
        ChangeStart,
        ChangeEnd,
        Jump,
    }

    /// Options for Paste.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum PasteOpt {
        #[default]
        None,
        Indent,
        CursorAtEnd,
    }

    /// Register for Yank.
    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub enum Register {
        Sink,
        Named(char),
        Append(char),
        Numbered(u8),
        Delete,
        Clipboard,
        Match,
        Insert,
        File,
        Cmd,
    }

    impl Default for Register {
        fn default() -> Self {
            Register::Clipboard
        }
    }

    /// VI mode.
    #[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
    pub enum Mode {
        #[default]
        Normal,
        Insert,
        Visual,
    }

    /// Status of the last parsed command.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum CommandState {
        #[default]
        None,
        Execute,
        Incomplete,
        Unknown,
    }

    /// Block-cursor modality.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum BlockCursor {
        BeforeChar,
        #[default]
        AfterChar,
    }

    /// Find mode.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum Find {
        #[default]
        None,
        Find,
        Till,
    }
    /// Search direction.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum Direction {
        #[default]
        Forward,
        Backward,
    }

    impl Direction {
        /// Multiplies two directions.
        #[allow(clippy::should_implement_trait)]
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
    pub enum VSelect {
        #[default]
        None,
        Range,
        Lines,
        Block,
    }

    /// Flag to sync any ranges with TextArea styles.
    #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
    pub enum SyncRanges {
        #[default]
        None,
        ToTextArea,
        FromTextArea,
    }
}

pub mod event {
    use rat_widget::event::{ConsumedEvent, Outcome, TextOutcome};

    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum VimOutcome {
        /// The given event has not been used at all.
        Continue,
        /// The event has been recognized, but the result was nil.
        /// Further processing for this event may stop.
        Unchanged,
        /// The event has been recognized and there is some change
        /// due to it.
        /// Further processing for this event may stop.
        /// Rendering the ui is advised.
        Changed,
        /// Text content has changed.
        TextChanged,
        /// Save requested
        SaveRequest,
        /// Reload requested
        ReloadRequest,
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

    impl From<TextOutcome> for VimOutcome {
        fn from(value: TextOutcome) -> Self {
            match value {
                TextOutcome::Continue => VimOutcome::Continue,
                TextOutcome::Unchanged => VimOutcome::Unchanged,
                TextOutcome::Changed => VimOutcome::Changed,
                TextOutcome::TextChanged => VimOutcome::TextChanged,
            }
        }
    }

    impl From<VimOutcome> for Outcome {
        fn from(value: VimOutcome) -> Self {
            match value {
                VimOutcome::Continue => Outcome::Continue,
                VimOutcome::Unchanged => Outcome::Unchanged,
                VimOutcome::Changed => Outcome::Changed,
                VimOutcome::TextChanged => Outcome::Changed,
                VimOutcome::SaveRequest => Outcome::Changed,
                VimOutcome::ReloadRequest => Outcome::Changed,
            }
        }
    }
}
