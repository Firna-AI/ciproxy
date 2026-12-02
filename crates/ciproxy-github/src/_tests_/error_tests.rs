//! Refusal diagnostics protect workspace text.

use std::error;

use super::{CreateLabelError, Error, WorkspaceText};

#[test]
fn refusal_errors_hide_workspace_text_when_formatted() {
    let name = "ciproxy-private-label";
    let message = "This workspace label cannot use that name.";
    let scale_set_refused = || Error::ScaleSetRefused {
        name: WorkspaceText::new(name),
        message: WorkspaceText::new(message),
    };
    let cases: [(&str, &dyn error::Error); 4] = [
        ("scale set refused", &scale_set_refused()),
        (
            "label refused",
            &CreateLabelError::Refused {
                message: WorkspaceText::new(message),
            },
        ),
        (
            "unchecked",
            &CreateLabelError::Unchecked(scale_set_refused()),
        ),
        (
            "unreconciled",
            &CreateLabelError::Unreconciled(scale_set_refused()),
        ),
    ];

    for (case, error) in cases {
        for (style, formatted) in [
            ("Display", format!("{error}")),
            ("Debug", format!("{error:?}")),
        ] {
            assert!(
                !formatted.contains(name),
                "{case} {style} exposed the name: {formatted}"
            );
            assert!(
                !formatted.contains(message),
                "{case} {style} exposed the message: {formatted}"
            );
        }
    }

    assert_eq!(WorkspaceText::new(name).for_workspace(), name);
    assert_eq!(WorkspaceText::new(message).for_workspace(), message);
}
