//! HTTP problems for label creation failures.

use axum::body::to_bytes;
use axum::response::IntoResponse;
use ciproxy_github::error::{CreateLabelError, Error, WorkspaceText};
use ciproxy_store_interface::error;
use serde_json::Value;

use super::ServiceResultExt;

#[tokio::test]
async fn create_label_errors_keep_dashboard_status_codes_and_messages() {
    let cases = [
        (
            "refused name",
            CreateLabelError::Refused {
                message: WorkspaceText::new("GitHub refused this exact label name."),
            },
            422,
            "github_label_refused",
            "GitHub refused this exact label name.",
        ),
        (
            "inactive organization during the name check",
            CreateLabelError::Unchecked(Error::OrganizationInactive),
            503,
            "unavailable",
            "The action could not finish. Try again.",
        ),
        (
            "store name conflict",
            CreateLabelError::NotSaved(error::Error::Conflict),
            409,
            "conflict",
            "This action conflicts with the current workspace state.",
        ),
        (
            "inactive organization during reconciliation",
            CreateLabelError::Unreconciled(Error::OrganizationInactive),
            409,
            "conflict",
            "This action conflicts with the current workspace state.",
        ),
    ];

    for (name, source, status, code, message) in cases {
        let response = Err::<(), _>(source).api().expect_err(name).into_response();
        assert_eq!(response.status().as_u16(), status, "{name}: status");
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect(name);
        let problem: Value = serde_json::from_slice(&body).expect(name);
        assert_eq!(problem["code"], code, "{name}: problem code");
        assert_eq!(problem["message"], message, "{name}: problem message");
    }
}
