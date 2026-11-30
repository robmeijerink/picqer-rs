//! Extras: the extra work done for fulfilment customers, with Picqer Fulfilment.
//!
//! An extra, such as a handwritten card, is made in Picqer and can only be read here. Every time
//! it is done, it is registered on a picklist, a receipt, a return or, for general work, on the
//! fulfilment customer itself. Registrations stay after a picklist is cancelled or a registration
//! is removed, with their status telling that they no longer count. These calls are not available
//! to the API keys of fulfilment customers.

use reqwest::Method;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::client::Client;
use crate::error::{Result, ValidationError};
use crate::http::{Request, segments};
use crate::ops::{Call, NoContent};
use crate::pagination::Page;
use crate::reported::Reported;
use crate::types::{
    DateTime, FulfilmentCustomerId, FulfilmentExtraId, FulfilmentExtraRegistrationId, PicklistId,
    ReceiptId, ReturnId, UserId,
};

/// An extra.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct FulfilmentExtra {
    /// The extra.
    pub idfulfilment_extra: FulfilmentExtraId,
    /// The name. Renaming an extra does not change its registrations.
    pub name: String,
    /// Your own reference, such as the article code in your invoicing software.
    pub reference: Option<String>,
    /// Whether the extra is active. Only an active extra can be registered.
    pub active: bool,
}

string_enum! {
    /// Whether a registration counts.
    pub enum RegistrationStatus {
        /// The registration counts.
        Active = "active",
        /// The picklist of the registration was cancelled.
        Cancelled = "cancelled",
        /// The registration was removed.
        Removed = "removed",
    }
}

/// What an extra is registered on.
///
/// Picqer keeps the number of the picklist, receipt or return on the registration, so it is still
/// there when the receipt or return is deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegistrationSubject {
    /// A picklist.
    Picklist {
        /// The picklist.
        idpicklist: PicklistId,
        /// The number of the picklist.
        picklistid: String,
    },
    /// A receipt.
    Receipt {
        /// The receipt.
        idreceipt: ReceiptId,
        /// The number of the receipt.
        receiptid: String,
    },
    /// A return.
    Return {
        /// The return.
        idreturn: ReturnId,
        /// The number of the return.
        returnid: String,
    },
    /// The fulfilment customer of the registration, for general work.
    FulfilmentCustomer,
    /// A kind of subject this crate does not know, as Picqer sent it.
    Other {
        /// The type Picqer reported.
        kind: String,
        /// The subject as Picqer sent it.
        raw: Value,
    },
}

impl RegistrationSubject {
    fn from_parts(kind: String, raw: Value) -> Result<Self, serde_json::Error> {
        #[derive(Deserialize)]
        struct Picklist {
            idpicklist: PicklistId,
            picklistid: String,
        }
        #[derive(Deserialize)]
        struct Receipt {
            idreceipt: ReceiptId,
            receiptid: String,
        }
        #[derive(Deserialize)]
        struct Return {
            idreturn: ReturnId,
            returnid: String,
        }

        Ok(match kind.as_str() {
            "picklist" => {
                let s: Picklist = serde_json::from_value(raw)?;
                Self::Picklist {
                    idpicklist: s.idpicklist,
                    picklistid: s.picklistid,
                }
            }
            "receipt" => {
                let s: Receipt = serde_json::from_value(raw)?;
                Self::Receipt {
                    idreceipt: s.idreceipt,
                    receiptid: s.receiptid,
                }
            }
            "return" => {
                let s: Return = serde_json::from_value(raw)?;
                Self::Return {
                    idreturn: s.idreturn,
                    returnid: s.returnid,
                }
            }
            "fulfilment_customer" => Self::FulfilmentCustomer,
            _ => Self::Other { kind, raw },
        })
    }
}

/// One time or more that an extra was done.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExtraRegistration {
    /// The registration.
    pub idfulfilment_extra_registration: FulfilmentExtraRegistrationId,
    /// The extra, as it is now.
    pub extra: FulfilmentExtra,
    /// The fulfilment customer of the subject.
    pub idfulfilment_customer: FulfilmentCustomerId,
    /// What the extra is registered on.
    pub subject: RegistrationSubject,
    /// How many times the extra was done.
    pub amount: u32,
    /// The user that registered the extra, or none when it was registered through the API.
    pub iduser: Option<UserId>,
    /// Whether the registration counts.
    pub status: Reported<RegistrationStatus>,
    /// When the extra was registered.
    pub created: DateTime,
    /// When the registration last changed, also when it was cancelled or removed.
    pub updated: DateTime,
}

impl<'de> Deserialize<'de> for ExtraRegistration {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Raw {
            idfulfilment_extra_registration: FulfilmentExtraRegistrationId,
            extra: FulfilmentExtra,
            idfulfilment_customer: FulfilmentCustomerId,
            subject_type: String,
            subject: Value,
            amount: u32,
            iduser: Option<UserId>,
            status: Reported<RegistrationStatus>,
            created: DateTime,
            updated: DateTime,
        }

        let raw = Raw::deserialize(deserializer)?;
        Ok(Self {
            idfulfilment_extra_registration: raw.idfulfilment_extra_registration,
            extra: raw.extra,
            idfulfilment_customer: raw.idfulfilment_customer,
            subject: RegistrationSubject::from_parts(raw.subject_type, raw.subject)
                .map_err(serde::de::Error::custom)?,
            amount: raw.amount,
            iduser: raw.iduser,
            status: raw.status,
            created: raw.created,
            updated: raw.updated,
        })
    }
}

/// How many times an extra was done, from 1 up to and including 99,999, which Picqer accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct ExtraAmount(u32);

impl ExtraAmount {
    /// The highest amount Picqer accepts.
    pub const MAX: u32 = 99_999;

    /// Validates an amount.
    pub fn new(amount: u32) -> Result<Self, ValidationError> {
        if !(1..=Self::MAX).contains(&amount) {
            return Err(ValidationError::new(
                "extra amount",
                format!("{amount} is not between 1 and {}", Self::MAX),
            ));
        }
        Ok(Self(amount))
    }

    /// The amount.
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// An extra to register.
///
/// Picqer refuses an inactive extra, and a receipt or return that is not for a fulfilment customer,
/// with [`crate::ErrorCode::WrongStatus`]. Registering always makes a new registration, also when
/// the extra is already registered on the same subject.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct NewExtraRegistration {
    idfulfilment_extra: FulfilmentExtraId,
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<ExtraAmount>,
}

impl NewExtraRegistration {
    /// Registers an extra once.
    pub fn new(idfulfilment_extra: FulfilmentExtraId) -> Self {
        Self {
            idfulfilment_extra,
            amount: None,
        }
    }

    /// Sets how many times the extra was done.
    pub fn amount(mut self, amount: ExtraAmount) -> Self {
        self.amount = Some(amount);
        self
    }
}

/// A new amount for a registration, which is all that can be changed.
///
/// It can be changed after the picklist, receipt or return is completed, but not after the
/// registration was cancelled or removed, which Picqer answers as not found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RegistrationChanges {
    amount: ExtraAmount,
    #[serde(skip_serializing_if = "Option::is_none")]
    previous_amount: Option<ExtraAmount>,
}

impl RegistrationChanges {
    /// Sets the amount.
    pub fn new(amount: ExtraAmount) -> Self {
        Self {
            amount,
            previous_amount: None,
        }
    }

    /// Only changes the amount when it still is this one. Otherwise Picqer refuses the change
    /// with [`crate::ErrorCode::PropertyLocked`] and puts the current amount in
    /// [`crate::ApiError::context`], under `amount`.
    pub fn previous_amount(mut self, previous_amount: ExtraAmount) -> Self {
        self.previous_amount = Some(previous_amount);
        self
    }
}

/// Filters for listing extras.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtraQuery {
    inactive: bool,
    reference: Option<String>,
    before_id: Option<FulfilmentExtraId>,
}

impl ExtraQuery {
    /// No filters: the active extras.
    pub fn new() -> Self {
        Self::default()
    }

    /// Lists the inactive extras instead of the active ones. Picqer takes any value as yes, so
    /// this is only sent when set.
    pub fn inactive(mut self) -> Self {
        self.inactive = true;
        self
    }

    /// Lists the extras with this reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Lists the extras with a lower `idfulfilment_extra` than this one.
    pub fn before_id(mut self, id: FulfilmentExtraId) -> Self {
        self.before_id = Some(id);
        self
    }

    fn pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if self.inactive {
            pairs.push(("inactive", "true".to_owned()));
        }
        if let Some(reference) = &self.reference {
            pairs.push(("reference", reference.clone()));
        }
        if let Some(id) = self.before_id {
            pairs.push(("beforeid", id.to_string()));
        }
        pairs
    }
}

/// Filters for listing the registrations of all fulfilment customers.
///
/// For the registrations of a period, filter on [`RegistrationStatus::Active`] with
/// [`RegistrationQuery::created_after`] at its start and [`RegistrationQuery::created_before`] at
/// the start of the next one. To keep a copy in sync, leave out the status and ask for the
/// registrations updated after the start of the previous sync.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegistrationQuery {
    idfulfilment_customer: Option<FulfilmentCustomerId>,
    idfulfilment_extra: Option<FulfilmentExtraId>,
    status: Option<RegistrationStatus>,
    created_after: Option<DateTime>,
    created_before: Option<DateTime>,
    updated_after: Option<DateTime>,
    before_id: Option<FulfilmentExtraRegistrationId>,
}

impl RegistrationQuery {
    /// No filters: every registration, also the cancelled and removed ones.
    pub fn new() -> Self {
        Self::default()
    }

    /// Lists the registrations of a fulfilment customer, on any subject.
    pub fn idfulfilment_customer(mut self, customer: FulfilmentCustomerId) -> Self {
        self.idfulfilment_customer = Some(customer);
        self
    }

    /// Lists the registrations of an extra.
    pub fn idfulfilment_extra(mut self, extra: FulfilmentExtraId) -> Self {
        self.idfulfilment_extra = Some(extra);
        self
    }

    /// Lists the registrations with this status.
    pub fn status(mut self, status: RegistrationStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Lists the registrations made at or after this moment.
    pub fn created_after(mut self, moment: DateTime) -> Self {
        self.created_after = Some(moment);
        self
    }

    /// Lists the registrations made before this moment.
    pub fn created_before(mut self, moment: DateTime) -> Self {
        self.created_before = Some(moment);
        self
    }

    /// Lists the registrations changed at or after this moment.
    pub fn updated_after(mut self, moment: DateTime) -> Self {
        self.updated_after = Some(moment);
        self
    }

    /// Lists the registrations with a lower `idfulfilment_extra_registration` than this one.
    pub fn before_id(mut self, id: FulfilmentExtraRegistrationId) -> Self {
        self.before_id = Some(id);
        self
    }

    fn pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        let mut push = |name: &'static str, value: Option<String>| {
            if let Some(value) = value {
                pairs.push((name, value));
            }
        };
        push(
            "idfulfilment_customer",
            self.idfulfilment_customer.map(|id| id.to_string()),
        );
        push(
            "idfulfilment_extra",
            self.idfulfilment_extra.map(|id| id.to_string()),
        );
        push(
            "status",
            self.status.map(|status| status.as_str().to_owned()),
        );
        push(
            "created_after",
            self.created_after.map(|moment| moment.to_string()),
        );
        push(
            "created_before",
            self.created_before.map(|moment| moment.to_string()),
        );
        push(
            "updated_after",
            self.updated_after.map(|moment| moment.to_string()),
        );
        push("beforeid", self.before_id.map(|id| id.to_string()));
        pairs
    }
}

/// What an extra is registered on, or listed for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExtraTarget {
    /// A picklist.
    Picklist(PicklistId),
    /// A receipt, which must be a receipt of version 2.
    Receipt(ReceiptId),
    /// A return.
    Return(ReturnId),
    /// A fulfilment customer, for general work. Its list holds only this general work.
    FulfilmentCustomer(FulfilmentCustomerId),
}

impl ExtraTarget {
    fn segments(self) -> Vec<String> {
        match self {
            Self::Picklist(id) => segments(&[&"picklists", &id, &"extras"]),
            Self::Receipt(id) => segments(&[&"receipts", &id, &"extras"]),
            Self::Return(id) => segments(&[&"returns", &id, &"extras"]),
            Self::FulfilmentCustomer(id) => {
                segments(&[&"fulfilment", &"customers", &id, &"extras"])
            }
        }
    }
}

pub(crate) fn list(query: &ExtraQuery, page: Page) -> Call<Vec<FulfilmentExtra>> {
    let mut request = Request::new(Method::GET, segments(&[&"fulfilment", &"extras"]));
    for (name, value) in query.pairs() {
        request = request.query(name, value);
    }
    Call::new(page.apply(request))
}

pub(crate) fn get(id: FulfilmentExtraId) -> Call<FulfilmentExtra> {
    Call::new(Request::new(
        Method::GET,
        segments(&[&"fulfilment", &"extras", &id]),
    ))
}

pub(crate) fn registrations(query: &RegistrationQuery, page: Page) -> Call<Vec<ExtraRegistration>> {
    let mut request = Request::new(
        Method::GET,
        segments(&[&"fulfilment", &"extras", &"registrations"]),
    );
    for (name, value) in query.pairs() {
        request = request.query(name, value);
    }
    Call::new(page.apply(request))
}

pub(crate) fn for_target(target: ExtraTarget, page: Page) -> Call<Vec<ExtraRegistration>> {
    Call::new(page.apply(Request::new(Method::GET, target.segments())))
}

pub(crate) fn register(
    target: ExtraTarget,
    registration: &NewExtraRegistration,
) -> Result<Call<ExtraRegistration>> {
    Ok(Call::new(
        Request::new(Method::POST, target.segments()).json_body(registration)?,
    ))
}

pub(crate) fn update(
    id: FulfilmentExtraRegistrationId,
    changes: &RegistrationChanges,
) -> Result<Call<ExtraRegistration>> {
    Ok(Call::new(
        Request::new(
            Method::PUT,
            segments(&[&"fulfilment", &"extras", &"registrations", &id]),
        )
        .json_body(changes)?,
    ))
}

pub(crate) fn delete(id: FulfilmentExtraRegistrationId) -> NoContent {
    NoContent::new(Request::new(
        Method::DELETE,
        segments(&[&"fulfilment", &"extras", &"registrations", &id]),
    ))
}

macro_rules! fulfilment_extras_methods {
    ($($async:ident)?; $($await:ident)?) => {
        /// Lists one page of the extras, newest first. Picqer refuses an offset above 10,000.
        pub $($async)? fn list(
            &self,
            query: &$crate::fulfilment_extras::ExtraQuery,
            page: $crate::pagination::Page,
        ) -> $crate::error::Result<Vec<$crate::fulfilment_extras::FulfilmentExtra>> {
            self.client.execute($crate::fulfilment_extras::list(query, page)) $(.$await)?
        }

        /// Lists all the extras that match a query, following the pages by id.
        pub $($async)? fn list_all(
            &self,
            query: &$crate::fulfilment_extras::ExtraQuery,
        ) -> $crate::error::Result<Vec<$crate::fulfilment_extras::FulfilmentExtra>> {
            $crate::pagination::collect_before_id!(query, idfulfilment_extra => self.client.execute($crate::fulfilment_extras::list(&query, $crate::pagination::Page::FIRST)) $(.$await)?)
        }

        /// Fetches an extra, also an inactive one.
        pub $($async)? fn get(
            &self,
            id: $crate::types::FulfilmentExtraId,
        ) -> $crate::error::Result<$crate::fulfilment_extras::FulfilmentExtra> {
            self.client.execute($crate::fulfilment_extras::get(id)) $(.$await)?
        }

        /// Lists one page of the registrations of all fulfilment customers, newest first. Picqer
        /// refuses an offset above 10,000.
        pub $($async)? fn registrations(
            &self,
            query: &$crate::fulfilment_extras::RegistrationQuery,
            page: $crate::pagination::Page,
        ) -> $crate::error::Result<Vec<$crate::fulfilment_extras::ExtraRegistration>> {
            self.client.execute($crate::fulfilment_extras::registrations(query, page)) $(.$await)?
        }

        /// Lists all the registrations that match a query, following the pages by id.
        pub $($async)? fn registrations_all(
            &self,
            query: &$crate::fulfilment_extras::RegistrationQuery,
        ) -> $crate::error::Result<Vec<$crate::fulfilment_extras::ExtraRegistration>> {
            $crate::pagination::collect_before_id!(query, idfulfilment_extra_registration => self.client.execute($crate::fulfilment_extras::registrations(&query, $crate::pagination::Page::FIRST)) $(.$await)?)
        }

        /// Lists one page of the registrations on a subject, also the cancelled and removed ones.
        pub $($async)? fn for_target(
            &self,
            target: $crate::fulfilment_extras::ExtraTarget,
            page: $crate::pagination::Page,
        ) -> $crate::error::Result<Vec<$crate::fulfilment_extras::ExtraRegistration>> {
            self.client.execute($crate::fulfilment_extras::for_target(target, page)) $(.$await)?
        }

        /// Lists all the registrations on a subject, following the pages.
        pub $($async)? fn for_target_all(
            &self,
            target: $crate::fulfilment_extras::ExtraTarget,
        ) -> $crate::error::Result<Vec<$crate::fulfilment_extras::ExtraRegistration>> {
            $crate::pagination::collect_pages!(page => self.client.execute($crate::fulfilment_extras::for_target(target, page)) $(.$await)?)
        }

        /// Registers an extra on a subject and returns the registration.
        pub $($async)? fn register(
            &self,
            target: $crate::fulfilment_extras::ExtraTarget,
            registration: &$crate::fulfilment_extras::NewExtraRegistration,
        ) -> $crate::error::Result<$crate::fulfilment_extras::ExtraRegistration> {
            self.client.execute($crate::fulfilment_extras::register(target, registration)?) $(.$await)?
        }

        /// Changes the amount of a registration and returns it.
        pub $($async)? fn update(
            &self,
            id: $crate::types::FulfilmentExtraRegistrationId,
            changes: &$crate::fulfilment_extras::RegistrationChanges,
        ) -> $crate::error::Result<$crate::fulfilment_extras::ExtraRegistration> {
            self.client.execute($crate::fulfilment_extras::update(id, changes)?) $(.$await)?
        }

        /// Removes a registration. It stays in the lists with the status
        /// [`RegistrationStatus::Removed`](crate::fulfilment_extras::RegistrationStatus::Removed).
        pub $($async)? fn delete(
            &self,
            id: $crate::types::FulfilmentExtraRegistrationId,
        ) -> $crate::error::Result<()> {
            self.client.execute($crate::fulfilment_extras::delete(id)) $(.$await)?
        }
    };
}

#[cfg(feature = "blocking")]
pub(crate) use fulfilment_extras_methods;

/// Operations on extras and their registrations.
#[derive(Debug, Clone, Copy)]
pub struct FulfilmentExtras<'a> {
    pub(crate) client: &'a Client,
}

impl FulfilmentExtras<'_> {
    fulfilment_extras_methods!(async; await);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_amount_is_between_one_and_the_maximum() {
        assert!(ExtraAmount::new(0).is_err());
        assert_eq!(ExtraAmount::new(1).unwrap().get(), 1);
        assert_eq!(ExtraAmount::new(99_999).unwrap().get(), 99_999);
        assert!(ExtraAmount::new(100_000).is_err());
    }

    #[test]
    fn a_registration_sends_the_amount_only_when_set() {
        let once = NewExtraRegistration::new(FulfilmentExtraId(14));
        assert_eq!(
            serde_json::to_value(once).unwrap(),
            serde_json::json!({"idfulfilment_extra": 14})
        );
        let twice = once.amount(ExtraAmount::new(2).unwrap());
        assert_eq!(
            serde_json::to_value(twice).unwrap(),
            serde_json::json!({"idfulfilment_extra": 14, "amount": 2})
        );
    }

    #[test]
    fn changes_send_the_previous_amount_only_when_set() {
        let changes = RegistrationChanges::new(ExtraAmount::new(3).unwrap());
        assert_eq!(
            serde_json::to_value(changes).unwrap(),
            serde_json::json!({"amount": 3})
        );
        let changes = changes.previous_amount(ExtraAmount::new(2).unwrap());
        assert_eq!(
            serde_json::to_value(changes).unwrap(),
            serde_json::json!({"amount": 3, "previous_amount": 2})
        );
    }

    #[test]
    fn targets_have_their_own_paths() {
        assert_eq!(
            ExtraTarget::Picklist(PicklistId(1)).segments(),
            ["picklists", "1", "extras"]
        );
        assert_eq!(
            ExtraTarget::Receipt(ReceiptId(2)).segments(),
            ["receipts", "2", "extras"]
        );
        assert_eq!(
            ExtraTarget::Return(ReturnId(3)).segments(),
            ["returns", "3", "extras"]
        );
        assert_eq!(
            ExtraTarget::FulfilmentCustomer(FulfilmentCustomerId(4)).segments(),
            ["fulfilment", "customers", "4", "extras"]
        );
    }

    #[test]
    fn filters_use_their_wire_names() {
        assert!(ExtraQuery::new().pairs().is_empty());
        let query = ExtraQuery::new()
            .inactive()
            .reference("EXT-CARD")
            .before_id(FulfilmentExtraId(12));
        assert_eq!(
            query.pairs(),
            vec![
                ("inactive", "true".to_owned()),
                ("reference", "EXT-CARD".to_owned()),
                ("beforeid", "12".to_owned()),
            ]
        );

        assert!(RegistrationQuery::new().pairs().is_empty());
        let start: DateTime = "2026-11-01 00:00:00".parse().unwrap();
        let end: DateTime = "2026-12-01 00:00:00".parse().unwrap();
        let query = RegistrationQuery::new()
            .idfulfilment_customer(FulfilmentCustomerId(3))
            .idfulfilment_extra(FulfilmentExtraId(14))
            .status(RegistrationStatus::Active)
            .created_after(start)
            .created_before(end)
            .updated_after(start)
            .before_id(FulfilmentExtraRegistrationId(8124));
        assert_eq!(
            query.pairs(),
            vec![
                ("idfulfilment_customer", "3".to_owned()),
                ("idfulfilment_extra", "14".to_owned()),
                ("status", "active".to_owned()),
                ("created_after", "2026-11-01 00:00:00".to_owned()),
                ("created_before", "2026-12-01 00:00:00".to_owned()),
                ("updated_after", "2026-11-01 00:00:00".to_owned()),
                ("beforeid", "8124".to_owned()),
            ]
        );
    }

    #[test]
    fn an_unknown_subject_is_kept_as_sent() {
        let subject =
            RegistrationSubject::from_parts("order".to_owned(), serde_json::json!({"idorder": 5}))
                .unwrap();
        assert_eq!(
            subject,
            RegistrationSubject::Other {
                kind: "order".to_owned(),
                raw: serde_json::json!({"idorder": 5}),
            }
        );
    }
}
