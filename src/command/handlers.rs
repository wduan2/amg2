use std::collections::HashMap;
use std::iter::Peekable;
use std::vec::IntoIter;
use crate::arg_option_map;
use crate::error::AppError;

use super::args::{
    CommandArgOption, CommandArgs,
    WEBSITE_ARG, WEBSITE_SHORT_ARG, USERNAME_ARG, USERNAME_SHORT_ARG, PASSWORD_ARG, PASSWORD_SHORT_ARG
};

pub fn add(raw_args: Peekable<IntoIter<String>>) -> Result<(), AppError> {
    let arg_option_map = arg_option_map!(
        WEBSITE_ARG, WEBSITE_SHORT_ARG, true, true,
        USERNAME_ARG, USERNAME_SHORT_ARG, true, true,
        PASSWORD_ARG, PASSWORD_SHORT_ARG, true, true
    );

    let args = CommandArgs::build(raw_args, arg_option_map)?;

    // TODO: store these (step 3.1); the `_` prefix silences "unused variable" until then
    let _website = args.require(WEBSITE_ARG)?;
    let _username = args.require(USERNAME_ARG)?;
    let _password = args.require(PASSWORD_ARG)?;

    Ok(())
}
