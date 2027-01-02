use crate::error::VimError;
use crate::handle::query::q_clipboard;
use crate::vim_data::Register;
use crate::{META_YANK, VI};
use rat_widget::textarea::TextAreaState;

pub fn yank_str(
    s: &str,
    register: Register,
    deletion: bool,
    state: &TextAreaState,
    vi: &mut VI,
) -> Result<(), VimError> {
    vi.meta_change |= META_YANK;
    match register {
        Register::Default => {
            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_str(&mut vi.yank.numbered[1], false, s.to_string());
            }
            copy_to_register_str(&mut vi.yank.numbered[0], false, s.to_string());
        }
        Register::Named(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            copy_to_register_str(&mut vi.yank.named[register], false, s.to_string());

            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_str(&mut vi.yank.numbered[1], false, s.to_string());
            }
            copy_to_register_str(&mut vi.yank.numbered[0], false, s.to_string());
        }
        Register::Append(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            copy_to_register_str(&mut vi.yank.named[register], false, s.to_string());

            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_str(&mut vi.yank.numbered[1], false, s.to_string());
            }
            copy_to_register_str(&mut vi.yank.numbered[0], false, s.to_string());
        }
        Register::Numbered(r) => {
            let register = r as usize;
            copy_to_register_str(&mut vi.yank.numbered[register], false, s.to_string());

            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_str(&mut vi.yank.numbered[1], false, s.to_string());
            }
            copy_to_register_str(&mut vi.yank.numbered[0], false, s.to_string());
        }
        Register::Clipboard => {
            if let Some(clip) = q_clipboard(state) {
                _ = clip.set_string(s.as_ref());
            }

            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_str(&mut vi.yank.numbered[1], false, s.to_string());
            }
            copy_to_register_str(&mut vi.yank.numbered[0], false, s.to_string());
        }
        Register::Sink => {}
        Register::Match | Register::Insert | Register::File | Register::Cmd => {
            Err(VimError::InvalidCommand)?
        }
    }

    Ok(())
}

pub fn yank_vec(
    vec: Vec<String>,
    register: Register,
    deletion: bool,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<(), VimError> {
    vi.meta_change |= META_YANK;
    match register {
        Register::Default => {
            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_vec(&mut vi.yank.numbered[1], false, vec.clone());
            }
            vi.yank.numbered[0].clear();
            copy_to_register_vec(&mut vi.yank.numbered[0], false, vec);
        }
        Register::Named(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            copy_to_register_vec(&mut vi.yank.named[register], false, vec.clone());

            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_vec(&mut vi.yank.numbered[1], false, vec.clone());
            }
            copy_to_register_vec(&mut vi.yank.numbered[0], false, vec);
        }
        Register::Append(r) => {
            let register = (u8::try_from(r).expect("u8") - b'a') as usize;
            copy_to_register_vec(&mut vi.yank.named[register], true, vec.clone());

            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_vec(&mut vi.yank.numbered[1], true, vec.clone());
            }
            copy_to_register_vec(&mut vi.yank.numbered[0], true, vec);
        }
        Register::Numbered(r) => {
            let register = r as usize;
            copy_to_register_vec(&mut vi.yank.named[register], false, vec.clone());

            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_vec(&mut vi.yank.numbered[1], false, vec.clone());
            }
            copy_to_register_vec(&mut vi.yank.numbered[0], false, vec);
        }
        Register::Clipboard => {
            let mut text = vi.tmp.alloc_str();
            for s in &vec {
                text.push_str(&s);
                text.push('\n');
            }
            if let Some(clip) = q_clipboard(state) {
                _ = clip.set_string(text.as_ref());
            }

            if deletion {
                vi.yank.numbered[1..=9].rotate_right(1);
                copy_to_register_vec(&mut vi.yank.numbered[1], false, vec.clone());
            }
            copy_to_register_vec(&mut vi.yank.named[0], false, vec);
        }
        Register::Sink => {}
        Register::Match | Register::Insert | Register::File | Register::Cmd => {
            Err(VimError::InvalidCommand)?
        }
    }

    Ok(())
}

fn copy_to_register_vec(target: &mut Vec<String>, append: bool, vec: Vec<String>) {
    if append {
        for v in vec {
            target.push(v);
        }
    } else {
        target.clear();
        for v in vec {
            target.push(v);
        }
    }
}

fn copy_to_register_str(register: &mut Vec<String>, append: bool, str: String) {
    if append {
        if register.len() == 0 {
            register.push(str);
        } else if register.len() == 1 {
            register[0].push_str(&str);
        } else {
            register.clear();
            register.push(str);
        }
    } else {
        register.clear();
        register.push(str);
    }
}
