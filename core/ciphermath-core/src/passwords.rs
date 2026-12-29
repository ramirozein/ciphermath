use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

use crate::ToolError;

pub const MIN_LENGTH: usize = 16;
pub const MAX_LENGTH: usize = 128;
pub const DEFAULT_LENGTH: usize = 24;

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
pub enum Group {
    Uppercase,
    Lowercase,
    Numbers,
    Symbols,
}

pub const GROUPS: [Group; 4] = [
    Group::Uppercase,
    Group::Lowercase,
    Group::Numbers,
    Group::Symbols,
];

impl Group {
    fn characters(self) -> &'static [u8] {
        match self {
            Self::Uppercase => b"ABCDEFGHIJKLMNOPQRSTUVWXYZ",
            Self::Lowercase => b"abcdefghijklmnopqrstuvwxyz",
            Self::Numbers => b"0123456789",
            Self::Symbols => b"!@#$%^&*()-_=+",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    length: usize,
    groups: Vec<Group>,
}

pub(crate) fn generate(Input { length, groups }: Input) -> Result<Zeroizing<String>, ToolError> {
    if !(MIN_LENGTH..=MAX_LENGTH).contains(&length) {
        return Err(ToolError::invalid(
            "PASSWORD_INVALID_LENGTH",
            "Choose a password length from 16 to 128.",
        ));
    }
    if groups.is_empty() {
        return Err(ToolError::invalid(
            "PASSWORD_GROUP_REQUIRED",
            "Select at least one character group.",
        ));
    }

    let groups: Vec<_> = GROUPS
        .into_iter()
        .filter(|group| groups.contains(group))
        .map(Group::characters)
        .collect();
    let alphabet: Vec<_> = groups
        .iter()
        .flat_map(|group| group.iter().copied())
        .collect();
    let ceiling = 256 - 256 % alphabet.len();
    let mut random = Zeroizing::new([0; MAX_LENGTH]);
    let mut candidate = Zeroizing::new(String::with_capacity(length));

    // Reject whole candidates to keep the distribution uniform among valid passwords.
    loop {
        while candidate.len() < length {
            getrandom::fill(&mut random[..length]).map_err(|_| ToolError::FAILED)?;
            let remaining = length - candidate.len();
            candidate.extend(
                random[..length]
                    .iter()
                    .copied()
                    .filter(|&byte| usize::from(byte) < ceiling)
                    .map(|byte| char::from(alphabet[usize::from(byte) % alphabet.len()]))
                    .take(remaining),
            );
        }
        if groups
            .iter()
            .all(|group| candidate.bytes().any(|byte| group.contains(&byte)))
        {
            return Ok(candidate);
        }
        candidate.zeroize();
    }
}
