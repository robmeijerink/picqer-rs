//! Lists the extras, registers one on a fulfilment customer, changes its amount and removes it.
//!
//! The extras are made in Picqer; this needs an active one. A removed registration stays listed
//! with the status `removed`.
//!
//! ```sh
//! cargo run --example fulfilment_extras -- <idfulfilment_customer>
//! ```

mod common;

use picqer_rs::fulfilment_extras::{
    ExtraAmount, ExtraQuery, ExtraTarget, NewExtraRegistration, RegistrationChanges,
    RegistrationQuery, RegistrationStatus,
};
use picqer_rs::types::FulfilmentCustomerId;

#[tokio::main]
async fn main() -> picqer_rs::Result<()> {
    let customer = FulfilmentCustomerId(
        std::env::args()
            .nth(1)
            .and_then(|id| id.parse().ok())
            .expect("a fulfilment customer id"),
    );
    let client = common::client();
    let extras = client.fulfilment_extras();

    let active = extras.list_all(&ExtraQuery::new()).await?;
    println!("{} active extra(s)", active.len());
    let Some(extra) = active.first() else {
        println!("make an active extra in Picqer first");
        return Ok(());
    };

    let target = ExtraTarget::FulfilmentCustomer(customer);
    let amount = ExtraAmount::new(2).expect("2 is a valid amount");
    let registration = extras
        .register(
            target,
            &NewExtraRegistration::new(extra.idfulfilment_extra).amount(amount),
        )
        .await?;
    println!(
        "registered {} {} time(s)",
        registration.extra.name, registration.amount
    );

    let id = registration.idfulfilment_extra_registration;
    let changes = RegistrationChanges::new(ExtraAmount::new(3).expect("3 is a valid amount"))
        .previous_amount(amount);
    let changed = extras.update(id, &changes).await?;
    println!("changed to {} time(s)", changed.amount);

    extras.delete(id).await?;
    let counting = extras
        .registrations_all(
            &RegistrationQuery::new()
                .idfulfilment_customer(customer)
                .status(RegistrationStatus::Active),
        )
        .await?;
    println!("{} registration(s) that count", counting.len());

    Ok(())
}
