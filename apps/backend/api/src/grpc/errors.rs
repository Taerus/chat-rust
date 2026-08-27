use std::collections::HashMap;
use tonic::{Code, Status};
use tonic_types::{ErrorDetails, StatusExt};

pub(super) fn grpc_error(
    code: Code,
    reason: impl Into<String>,
    domain: impl Into<String>,
    message: impl Into<String>,
) -> Status {
    let message = message.into();

    let details = ErrorDetails::with_error_info(
        reason,
        domain,
        HashMap::new(),
    );

    Status::with_error_details(
        code,
        message,
        details,
    )
}