mod common;

use common::{created, error, respond, setup};
use picqer_rs::fulfilment_extras::{
    ExtraAmount, ExtraQuery, ExtraTarget, NewExtraRegistration, RegistrationChanges,
    RegistrationQuery, RegistrationStatus, RegistrationSubject,
};
use picqer_rs::pagination::Page;
use picqer_rs::types::{
    FulfilmentCustomerId, FulfilmentExtraId, FulfilmentExtraRegistrationId, PicklistId, ReceiptId,
    ReturnId, UserId,
};
use picqer_rs::{ErrorCode, Reported};
use serde_json::{Value, json};
use wiremock::matchers::{body_json, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, ResponseTemplate};

fn registration(id: u64) -> Value {
    json!({
        "idfulfilment_extra_registration": id,
        "extra": {"idfulfilment_extra": 14, "name": "Handwritten card", "reference": null, "active": true},
        "idfulfilment_customer": 3,
        "subject_type": "fulfilment_customer",
        "subject": null,
        "amount": 1,
        "iduser": null,
        "status": "active",
        "created": "2026-11-12 15:02:44",
        "updated": "2026-11-12 15:02:44"
    })
}

#[tokio::test]
async fn extras_are_listed_and_read() {
    let (server, client) = setup().await;
    Mock::given(method("GET"))
        .and(path("/fulfilment/extras"))
        .and(query_param("inactive", "true"))
        .and(query_param("reference", "EXT-CARD"))
        .respond_with(respond("fulfilment_extras"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/fulfilment/extras/14"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "idfulfilment_extra": 14, "name": "Handwritten card", "reference": "EXT-CARD", "active": false
        })))
        .mount(&server)
        .await;

    let query = ExtraQuery::new().inactive().reference("EXT-CARD");
    let extras = client
        .fulfilment_extras()
        .list(&query, Page::FIRST)
        .await
        .unwrap();
    assert_eq!(extras.len(), 2);
    assert_eq!(extras[0].idfulfilment_extra, FulfilmentExtraId(14));
    assert_eq!(extras[0].reference.as_deref(), Some("EXT-CARD"));
    assert_eq!(extras[1].reference, None);

    let extra = client
        .fulfilment_extras()
        .get(FulfilmentExtraId(14))
        .await
        .unwrap();
    assert!(!extra.active);
}

#[tokio::test]
async fn registrations_are_read_with_their_subject() {
    let (server, client) = setup().await;
    Mock::given(method("GET"))
        .and(path("/fulfilment/extras/registrations"))
        .and(query_param("idfulfilment_customer", "3"))
        .and(query_param("created_after", "2026-11-01 00:00:00"))
        .respond_with(respond("fulfilment_extra_registrations"))
        .expect(1)
        .mount(&server)
        .await;

    let query = RegistrationQuery::new()
        .idfulfilment_customer(FulfilmentCustomerId(3))
        .created_after("2026-11-01 00:00:00".parse().unwrap());
    let registrations = client
        .fulfilment_extras()
        .registrations(&query, Page::FIRST)
        .await
        .unwrap();
    assert_eq!(registrations.len(), 4);
    assert_eq!(
        registrations[0].subject,
        RegistrationSubject::Return {
            idreturn: ReturnId(2210),
            returnid: "R2026-1002".to_owned(),
        }
    );
    assert_eq!(
        registrations[1].subject,
        RegistrationSubject::Receipt {
            idreceipt: ReceiptId(5521),
            receiptid: "RC2026-1071".to_owned(),
        }
    );
    assert_eq!(
        registrations[1].status,
        Reported::Known(RegistrationStatus::Removed)
    );
    assert_eq!(
        registrations[2].subject,
        RegistrationSubject::FulfilmentCustomer
    );
    assert_eq!(registrations[2].amount, 200);
    assert_eq!(registrations[2].iduser, None);
    assert_eq!(
        registrations[3].subject,
        RegistrationSubject::Picklist {
            idpicklist: PicklistId(1025698),
            picklistid: "P2026-2041".to_owned(),
        }
    );
    assert_eq!(registrations[3].iduser, Some(UserId(2671)));
    assert_eq!(
        registrations[3].status,
        Reported::Known(RegistrationStatus::Cancelled)
    );
}

#[tokio::test]
async fn all_registrations_are_followed_by_id_instead_of_offset() {
    let (server, client) = setup().await;
    let first: Vec<Value> = (201..=300).rev().map(registration).collect();
    Mock::given(method("GET"))
        .and(path("/fulfilment/extras/registrations"))
        .and(query_param("status", "active"))
        .and(query_param_is_missing("beforeid"))
        .and(query_param_is_missing("offset"))
        .respond_with(ResponseTemplate::new(200).set_body_json(first))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/fulfilment/extras/registrations"))
        .and(query_param("status", "active"))
        .and(query_param("beforeid", "201"))
        .and(query_param_is_missing("offset"))
        .respond_with(ResponseTemplate::new(200).set_body_json(vec![registration(7)]))
        .expect(1)
        .mount(&server)
        .await;

    let query = RegistrationQuery::new().status(RegistrationStatus::Active);
    let all = client
        .fulfilment_extras()
        .registrations_all(&query)
        .await
        .unwrap();
    assert_eq!(all.len(), 101);
    assert_eq!(
        all.last().unwrap().idfulfilment_extra_registration,
        FulfilmentExtraRegistrationId(7)
    );
}

#[tokio::test]
async fn a_page_that_ignores_beforeid_is_refused() {
    let (server, client) = setup().await;
    let page: Vec<Value> = (1..=100).map(registration).collect();
    Mock::given(path("/fulfilment/extras/registrations"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page))
        .expect(2)
        .mount(&server)
        .await;

    let error = client
        .fulfilment_extras()
        .registrations_all(&RegistrationQuery::new())
        .await
        .unwrap_err();
    assert!(matches!(error, picqer_rs::Error::UnexpectedResponse(_)));
}

#[tokio::test]
async fn extras_are_registered_on_every_kind_of_subject() {
    let (server, client) = setup().await;
    let targets = [
        (ExtraTarget::Picklist(PicklistId(1)), "/picklists/1/extras"),
        (ExtraTarget::Receipt(ReceiptId(2)), "/receipts/2/extras"),
        (ExtraTarget::Return(ReturnId(3)), "/returns/3/extras"),
        (
            ExtraTarget::FulfilmentCustomer(FulfilmentCustomerId(4)),
            "/fulfilment/customers/4/extras",
        ),
    ];
    for (_, url) in targets {
        Mock::given(method("POST"))
            .and(path(url))
            .and(body_json(json!({"idfulfilment_extra": 14, "amount": 2})))
            .respond_with(created("fulfilment_extra_registration"))
            .expect(1)
            .mount(&server)
            .await;
    }

    let new = NewExtraRegistration::new(FulfilmentExtraId(14)).amount(ExtraAmount::new(2).unwrap());
    for (target, _) in targets {
        let registration = client
            .fulfilment_extras()
            .register(target, &new)
            .await
            .unwrap();
        assert_eq!(registration.amount, 2);
    }
}

#[tokio::test]
async fn the_registrations_of_a_subject_are_listed() {
    let (server, client) = setup().await;
    Mock::given(method("GET"))
        .and(path("/picklists/1025721/extras"))
        .respond_with(ResponseTemplate::new(200).set_body_json(vec![registration(8124)]))
        .expect(1)
        .mount(&server)
        .await;

    let registrations = client
        .fulfilment_extras()
        .for_target_all(ExtraTarget::Picklist(PicklistId(1025721)))
        .await
        .unwrap();
    assert_eq!(registrations.len(), 1);
}

#[tokio::test]
async fn an_outdated_previous_amount_reports_the_current_one() {
    let (server, client) = setup().await;
    Mock::given(method("PUT"))
        .and(path("/fulfilment/extras/registrations/8126"))
        .and(body_json(json!({"amount": 3, "previous_amount": 5})))
        .respond_with(error(400, "error_previous_amount"))
        .expect(1)
        .mount(&server)
        .await;

    let changes = RegistrationChanges::new(ExtraAmount::new(3).unwrap())
        .previous_amount(ExtraAmount::new(5).unwrap());
    let failure = client
        .fulfilment_extras()
        .update(FulfilmentExtraRegistrationId(8126), &changes)
        .await
        .unwrap_err();
    let api = failure.as_api().unwrap();
    assert_eq!(api.code, Some(Reported::Known(ErrorCode::PropertyLocked)));
    assert_eq!(api.context, Some(json!({"amount": 1})));
}

#[tokio::test]
async fn a_registration_is_changed_and_removed() {
    let (server, client) = setup().await;
    Mock::given(method("PUT"))
        .and(path("/fulfilment/extras/registrations/8126"))
        .and(body_json(json!({"amount": 2})))
        .respond_with(respond("fulfilment_extra_registration"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/fulfilment/extras/registrations/8126"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let changed = client
        .fulfilment_extras()
        .update(
            FulfilmentExtraRegistrationId(8126),
            &RegistrationChanges::new(ExtraAmount::new(2).unwrap()),
        )
        .await
        .unwrap();
    assert_eq!(changed.amount, 2);
    client
        .fulfilment_extras()
        .delete(FulfilmentExtraRegistrationId(8126))
        .await
        .unwrap();
}
