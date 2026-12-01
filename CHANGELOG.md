# Changelog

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
