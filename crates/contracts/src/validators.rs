//! A precompiled bundle of validators for every frozen schema the Phase 5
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
    pub footprint: Validator,
    pub part_type: Validator,
    pub checks_envelope: Validator,
    pub parts_response: Validator,
    pub nets_response: Validator,
    pub copper_response: Validator,
    pub connectivity_response: Validator,
    pub ratsnest_response: Validator,
    pub spatial_response: Validator,
    pub clearance_response: Validator,
    pub candidate_check_request: Validator,
    pub candidate_check_response: Validator,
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
            footprint: Validator::for_def(catalog, schema_ids::FOOTPRINT, "Footprint")?,
            part_type: Validator::for_def(catalog, schema_ids::PART_TYPE, "PartType")?,
            checks_envelope: Validator::for_def(
                catalog,
                schema_ids::CHECKS_ENVELOPE,
                "ChecksEnvelope",
            )?,
            parts_response: Validator::for_def(catalog, schema_ids::READ_MODELS, "PartsResponse")?,
            nets_response: Validator::for_def(catalog, schema_ids::READ_MODELS, "NetsResponse")?,
            copper_response: Validator::for_def(
                catalog,
                schema_ids::READ_MODELS,
                "CopperResponse",
            )?,
            connectivity_response: Validator::for_def(
                catalog,
                schema_ids::CONNECTIVITY,
                "ConnectivityResponse",
            )?,
            ratsnest_response: Validator::for_def(
                catalog,
                schema_ids::RATSNEST,
                "RatsnestResponse",
            )?,
            spatial_response: Validator::for_def(catalog, schema_ids::SPATIAL, "SpatialResponse")?,
            clearance_response: Validator::for_def(
                catalog,
                schema_ids::CLEARANCE,
                "ClearanceResponse",
            )?,
            candidate_check_request: Validator::for_def(
                catalog,
                schema_ids::CANDIDATE_CHECK,
                "CandidateCheckRequest",
            )?,
            candidate_check_response: Validator::for_def(
                catalog,
                schema_ids::CANDIDATE_CHECK,
                "CandidateCheckResponse",
            )?,
        })
    }
}
