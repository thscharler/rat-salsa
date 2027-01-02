# 0.3.0

* major once over.
    * parser uses a classic `Result<Option<T>, ParserError>` design for the
      return path.
    * event-handling restructured, add mappings for common keys and
      decent mouse handling. Switch to VimOutcome to indicate failed
      cmd-parsing. The primary hook to extend the cmd language.
        * `VI::retry_unknown()` restores a rejected cmd to cmd-editing
          mode.
    * expose the cmd-engine with VI::execute()
    * VI struct adds detail info from cmd-parsing.

* move the internal operations away from using TextArea functions for
  editing, instead directly operate with TextCore. This removes assumptions
  baked into those. (e.g. that there is a selection range.)

* it's still pretty slow though.
* it's still missing a lot of commands. Those vim docs are a pandoras box.

# 0.2.0

Initial release after refactoring the old rat-vim from the rat-experimental
space.

* rewrote cmd-line parsing from using a quirky coroutine to a pretty basic
  parser.
* see that everything still fits.
