# Changelog

## 1.4.0 - 2026-12-15

Follows the Picqer API changes of 8 December 2026.

- `picking_containers().unlink` takes the picklist out of a picking container, whatever the status of the picklist. The `picking_containers` example shows it.
- Document that allocating a concept or expected order with a virtual composition adds lines for its parts, which cannot be changed or taken out. The documentation of the orders still says such an order cannot be allocated; the account this crate was checked against allocated one.
- Refresh the snapshot of the documentation.

## 1.3.0 - 2026-12-07

Follows the Picqer API changes of 1 to 4 December 2026.

- Dimensions in millimeters, which Picqer stores since 3 December: `length_mm`, `width_mm` and `height_mm` on `Product`, `Packaging`, `BatchProduct` and the `RequestedParcel` of the shipping integration protocol, setters of the same names on `NewProduct` and `ProductChanges`, and `dimensions_mm` on `NewPackaging` and `PackagingChanges`, with the new type `Millimeters`. Setting a dimension in one unit unsets it in the other.
- The purchase price of a product at a supplier, added on 2 December: `purchase_price` on `Product` and `ProductSupplier`, and on `NewProduct`, `ProductChanges` (with `without_purchase_price`), `NewProductSupplier` and `ProductSupplierChanges` (with `without_purchase_price`), with the new type `PurchasePrice`, which is not negative.
- `FulfilmentCustomer::allowed_packagings` and the setter of the same name, added on 4 December.
- `Hook::idfulfilment_customer` and `NewHook::idfulfilment_customer`, documented on 1 December.
- `BatchProduct` also reads the weight and the dimensions in centimeters.
- `Shipment` also reads `idshippingprovider` and the label and tracking fields of the shipment itself (`labelurl`, `labelurl_pdf`, `labelurl_zpl`, `trackingcode`, `trackingurl`, `tracktraceurl`), which the example of the `picklists.shipments.created` webhook shows since 1 December. Picqer calls them deprecated in favour of `parcels`.
- The `product_suppliers` example sets a purchase price, and `tags_and_packagings` gives a packaging its dimensions in millimeters.
- Document that a packaging a fulfilment customer may not use is refused as packaging advice and for a shipment, and where the price of a new line of a purchase order starts.
- Require `serde_json` 1.0.157, which fixes RUSTSEC-2026-0649 and RUSTSEC-2026-0650: `WebhookPayload::from_slice` parses untrusted bodies. The lockfile also moves off the yanked `pin-project-lite` 0.2.17.
- Refresh the snapshot of the documentation.

## 1.2.0 - 2026-12-01

Follows the Picqer API changes of 11 and 19 November 2026.

- `ProductQuery`, `CustomerQuery`, `LocationQuery`, `ShipmentQuery`, `PurchaseOrderQuery`, `StockHistoryQuery` and `LocationStockHistoryQuery` have `since_id` and `before_id`, which Picqer accepts since 19 November, to page through a large list by id.
- Document that `returns().receive` is refused when a virtual composition is added to the stock, which products a return of an order gets since 19 November, and that `picklists().set_pick_locations` refuses a location in another warehouse since 11 November.
- Add the extras of Picqer Fulfilment, which Picqer added on 19 November: `fulfilment_extras()` with `list`, `get`, `registrations`, `for_target`, `register`, `update` and `delete`, and the types `FulfilmentExtra`, `ExtraRegistration`, `RegistrationSubject`, `RegistrationStatus`, `ExtraTarget`, `ExtraAmount`, `NewExtraRegistration`, `RegistrationChanges`, `ExtraQuery`, `RegistrationQuery`, `FulfilmentExtraId` and `FulfilmentExtraRegistrationId`. Their `list_all` and `registrations_all` follow the pages by id, because Picqer refuses an offset above 10,000 there.
- `ApiError::context` also reads `error_context`, which Picqer sends when a registration of an extra was changed in the meantime.
- Add the `fulfilment_extras` example.
- The weekly check of the documentation no longer takes the headings of the cookie banner for entries of the changelog.
- Refresh the snapshot of the documentation.

## 1.1.0 - 2026-11-16

Follows the Picqer API changes of 10 and 13 November 2026.

- Add the suppliers of a product, which a product can have more than one of since 13 November: `products().suppliers`, `supplier`, `add_supplier`, `update_supplier` and `remove_supplier`, with `NewProductSupplier`, `ProductSupplierChanges`, `SupplierProductCode` and `ProductSupplierId`. An account of Picqer Fulfilment can link one supplier per product. The rules for more than one supplier are taken from the documentation, because they could not be checked against such an account.
- `ProductSupplier` has `idproduct_supplier`, which the new calls take.
- `Language` has `De` and `Fr`, which Picqer accepts for orders, customers, purchase orders, suppliers and returns since 10 November. A fulfilment customer takes `de` only when German is an interface language of the account, and refuses `fr`.
- Add the `product_suppliers` example.
- Refresh the snapshot of the documentation.

## 1.0.0 - 2026-11-11

- Add an `examples` folder with a runnable example for every part of the crate, and an overview in `examples/README.md`.

## 0.1.0 - 2026-11-09

Initial release.

- Async client with authentication, validated request types, errors with the code of the API, rate limit handling (opt-in retry and throttle) and webhook signature verification.
- A blocking client behind the `blocking` feature.
- Products: products, product fields, tags, pricelists, stock, the stock history, parts and compositions, images, warehouse settings, price histories, expected deliveries, the locations of a product and moving stock.
- Orders and customers: orders, order fields, customers, customer fields, comments and backorders.
- Warehouse: warehouses, VAT groups, locations, location types and their stock history, picklists, picklist batches and their presets, picking containers, packagings, packing stations, shipping providers, shipments, templates and users.
- Purchasing and returns: suppliers, purchase orders, receipts and returns.
- Other: tasks, webhook subscriptions, stats, webshop orders, fulfilment customers and their reports, and the protocol of custom and external shipping providers.

A snapshot of the Picqer documentation is kept in `tests/docs` and compared with the published documentation every week.
