//! Map native FDA products and submissions without inferring product applicability.
use super::raw::{Application as RawApplication, Product, Submission};
use biodata::{Attribution, AuthorizationDate, AuthorizationEvent};
use biomcp_decode::BadReply;
#[cfg(feature = "fetch")]
use biomcp_fetch::RequestError;
#[cfg(feature = "fetch")]
use biomcp_types::{DrugFdaDocument, DrugFdaSubmission};
use biomcp_types::{DrugFdaIngredient, DrugFdaProduct, DrugFdaProperty};
/// One submission as BioData records: the submission and the application documents it lists,
/// `None` when the submission has no document list and empty when it lists none.
pub type SubmissionRecord = (
    biodata::DrugFdaSubmission,
    Option<Box<[biodata::DrugFdaDocument]>>,
);

impl Product {
    /// Map a native product without associating it with any submission.
    pub(super) fn mapped(&self) -> DrugFdaProduct {
        DrugFdaProduct {
            product_number: self.product_number.clone(),
            brand_name: self.brand_name.clone(),
            active_ingredients: self
                .active_ingredients
                .iter()
                .map(|i| DrugFdaIngredient {
                    name: i.name.clone(),
                    strength: i.strength.clone().map(Into::into),
                })
                .collect(),
            dosage_form: self.dosage_form.clone(),
            route: self.route.clone(),
            marketing_status: self.marketing_status.clone(),
            reference_drug: self.reference_drug.clone(),
            reference_standard: self.reference_standard.clone(),
            te_code: self.te_code.clone(),
        }
    }
}
impl Submission {
    /// The submission and its listed documents as BioData records, owned by their application,
    /// without assigning product applicability.
    pub(super) fn record(
        &self,
        application: &RawApplication,
    ) -> Result<SubmissionRecord, BadReply> {
        let submission = biodata::DrugFdaSubmission {
            event: AuthorizationEvent {
                record: application.application_number.clone(),
                product_number: None,
                jurisdiction: None,
                status: self.submission_status.clone(),
                kind: self.submission_type.clone(),
                dates: self
                    .submission_status_date
                    .map(|date| {
                        Ok(AuthorizationDate {
                            role: "submission_status_date".parse().map_err(|_| BadReply)?,
                            date,
                        })
                    })
                    .transpose()?
                    .into_iter()
                    .collect(),
                indication: None,
                attribution: Attribution {
                    approved: None,
                    published: None,
                    source: "drugsfda".parse().map_err(|_| BadReply)?,
                    record: Some(
                        application
                            .application_number
                            .to_string()
                            .parse()
                            .map_err(|_| BadReply)?,
                    ),
                    version: None,
                    release: None,
                    submitter: application.sponsor_name.clone(),
                    evaluated: None,
                    url: None,
                },
            },
            submission_number: self.submission_number.clone(),
            review_priority: self.review_priority.clone(),
            submission_class_code: self.submission_class_code.clone(),
            submission_class_code_description: self
                .submission_class_code_description
                .clone()
                .map(Into::into),
            submission_property_type: self.submission_property_type.as_ref().map(|p| {
                p.iter()
                    .map(|p| DrugFdaProperty {
                        code: p.code.clone(),
                    })
                    .collect()
            }),
        };
        let documents = self.application_docs.as_ref().map(|docs| {
            docs.iter()
                .map(|d| biodata::DrugFdaDocument {
                    id: d.id.clone(),
                    url: d.url.clone(),
                    date: d.date,
                    r#type: d.r#type.clone(),
                })
                .collect()
        });
        Ok((submission, documents))
    }
    /// The submission as BioMCP's reply row, its documents not yet read.
    #[cfg(feature = "fetch")]
    pub(super) fn mapped(
        &self,
        application: &RawApplication,
    ) -> Result<DrugFdaSubmission, RequestError> {
        let (submission, documents) = self
            .record(application)
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Drugsfda, Some(200)))?;
        Ok(DrugFdaSubmission {
            submission,
            supplement_purpose: None,
            application_docs: documents.map(|documents| {
                documents
                    .into_vec()
                    .into_iter()
                    .map(|document| DrugFdaDocument {
                        document,
                        text: None,
                    })
                    .collect()
            }),
        })
    }
}
