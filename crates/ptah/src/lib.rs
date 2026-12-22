//! Ptah theme creator library.

use std::{
    fmt::{Display, Formatter},
    io,
    process::{ExitCode, Termination},
};

pub mod colorscheme;
pub mod compiler;
pub mod contrast;

use colorscheme::{ClaimError, ColorError, ColorSchemeError};

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

#[derive(Debug)]
pub enum Error {
    /// A color scheme does not meet its accessibility claim.
    Claim(ClaimError),
    Color(ColorError),
    /// Every problem found in a color scheme.
    ColorScheme(Vec<ColorSchemeError>),
    System(io::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Claim(error) => error.fmt(f),
            Self::Color(error) => error.fmt(f),
            Self::ColorScheme(errors) => {
                for (index, error) in errors.iter().enumerate() {
                    if index > 0 {
                        f.write_str("\n")?;
                    }
                    error.fmt(f)?;
                }
                Ok(())
            }
            Self::System(error) => f.write_str(&error.to_string()),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Claim(error) => Some(error),
            Self::Color(error) => Some(error),
            // Displayed in full above, since there can be more than one.
            Self::ColorScheme(_) => None,
            Self::System(error) => Some(error),
        }
    }
}

impl From<ClaimError> for Error {
    fn from(value: ClaimError) -> Self {
        Self::Claim(value)
    }
}

impl From<ColorError> for Error {
    fn from(value: ColorError) -> Self {
        Self::Color(value)
    }
}

impl From<Vec<ColorSchemeError>> for Error {
    fn from(value: Vec<ColorSchemeError>) -> Self {
        Self::ColorScheme(value)
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::System(value)
    }
}

impl Termination for Error {
    fn report(self) -> std::process::ExitCode {
        match self {
            Self::Claim(_) | Self::Color(_) | Self::ColorScheme(_) | Self::System(_) => {
                ExitCode::from(1)
            }
        }
    }
}

/* ********************************************************************************************** *
 *                                             Tests                                              *
 * ********************************************************************************************** */

#[allow(non_snake_case)]
#[cfg(test)]
mod tests {}
