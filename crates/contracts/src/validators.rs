//! A precompiled bundle of validators for every frozen schema the Phase 2
//! implementation reads or writes. Compile once at startup and share.

use crate::catalog::Catalog;
use crate::error::ContractError;
use crate::schema_ids;
use crate::validator::Validator;

pub struct Validators {
    pub operation_envelope: Validator,
    pub operation_result: Validator,
    pub project_snapshot: Validator,
    pub create_project_request: Validator,
    pub history_response: Validator,
    pub lease_request: Validator,
    pub lease_state: Validator,
    pub error_envelope: Validator,
}

impl Validators {
    pub fn load(catalog: &Catalog) -> Result<Self, ContractError> {
        Ok(Self {
            operation_envelope: Validator::for_def(
                catalog,
                schema_ids::OPERATION_ENVELOPE,
                "OperationEnvelope",
            )?,
            operation_result: Validator::for_def(
                catalog,
                schema_ids::OPERATION_RESULT,
                "OperationResult",
            )?,
            project_snapshot: Validator::for_def(
                catalog,
                schema_ids::PROJECT_SNAPSHOT,
                "ProjectSnapshot",
            )?,
            create_project_request: Validator::for_def(
                catalog,
                schema_ids::API_LIFECYCLE,
                "CreateProjectRequest",
            )?,
            history_response: Validator::for_def(
                catalog,
                schema_ids::API_LIFECYCLE,
                "HistoryResponse",
            )?,
            lease_request: Validator::for_def(catalog, schema_ids::API_LIFECYCLE, "LeaseRequest")?,
            lease_state: Validator::for_def(catalog, schema_ids::API_LIFECYCLE, "LeaseState")?,
            error_envelope: Validator::for_def(
                catalog,
                schema_ids::API_LIFECYCLE,
                "ErrorEnvelope",
            )?,
        })
    }
}
