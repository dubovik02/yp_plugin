use std::{ffi::NulError, io};
use image::ImageError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ClientError {
    #[error("Input-output error: {0}")]
    Io(#[from] io::Error),

    #[error("Image decoding error: {0}")]
    ImageError(#[from] ImageError),

    #[error("Error while loading lib: {0}")]
    LibLoadingError(#[from] libloading::Error),

    #[error("NulError while transform to c-string: {0}")]
    NulError(#[from] NulError),

    #[error("Client error: {0}")]
    InternalError(#[from] Box<dyn std::error::Error>),
}