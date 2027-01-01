# @joai/sdk

## 18.4.0

### Minor Changes

- Add wallet signing methods and types for document signing: `requestPublicWalletChallenge` and `createWalletChallenge` plus the wallet signature proof and challenge types, and a `wallet` proof on `DocumentSignatureInput` / `PublicDocumentSignatureInput`.

## 18.3.0

### Minor Changes

- Add document signing methods: team signing state, source attachment, signers, sending, internal signing, signer links, voiding, plus public signing state, OTP requests and public signing.

## 18.2.1

### Patch Changes

- Add manager-side pending absence cancellation (`DELETE /v1/teams/{team}/staff/absences/{absence}`).

## 18.2.0

### Minor Changes

- Staff workforce management: place-scoped time punches, absence documents and overlap validation, payroll variance/overtime/rounding/rollups, per-type leave balances with carryover expiry, correction withdrawal, bulk shifts, shift templates, open-shift claiming and shift swaps.

## 18.1.1

### Patch Changes

- Remove the `mobile` device resource; native app push registrations use the shared `installs` resource (`POST /v1/installs`, `POST /v1/installs/opt-out`).

## 18.0.4

### Patch Changes

- 74d093b: Add checkout preview totals with included VAT breakdown.
- Updated dependencies [14a30f0]
- Updated dependencies [ad8a309]
  - @joai/core@5.7.4

## 18.0.3

### Patch Changes

- 2d5fc3f: Add generic booking resource policy, areas and resources, spatial layout, resource blocks, resource board, booking lifecycle, deposits, waitlist self-service, place-scoped multi-location booking, and operational report types and SDK methods.
- 74aebf7: Add SVG, Markdown, HTML and 3D model media MIME types plus 4:5 and 21:9 aspect ratios, optional element previews (mediaId, mime, posterMediaId, aspect, loop), preview upload type, and optional deliverable metadata on project exports and shared artifacts.
- Updated dependencies [2d5fc3f]
- Updated dependencies [74aebf7]
  - @joai/core@5.7.3

## 18.0.2

### Patch Changes

- 9a77240: Add fixed asset register SDK types and methods: fixed asset list/options/get/create/update, depreciation preview/book/reopen, disposal preview/dispose, asset register and CSV import. Also add the `acquisition` tax code kind and the `depreciation` and `disposal` ledger source types.
- e4fc6a1: Add appointment calendar time blocks, service-aware meeting fields, and appointment time-block/reschedule SDK methods.
- a858780: Use active team users as appointment staff with staff-scoped availability, booking, and time blocks; add a shared `UserSimple` user reference type, the appointment staff listing SDK method, and remove legacy agent-id payloads from staff endpoints.
- 52ab73f: Support selecting an A/B test variant for campaign test sends, store A/B subjects on campaign templates, and include structured draft payload metadata.
- d30d874: Add campaign channel readiness status, duplicate, usage stats fields, and email-address test sends.
- 20d1cea: Add public campaign subscription payload/result types and `client.campaigns.subscribe` for double opt-in signups.
- d30d874: Add saved campaign template types and SDK resource methods.
- ef6f2b8: Add contact suppression and audience growth types and SDK methods, email block/preheader and A/B subject campaign fields, campaign-event automation trigger types, warp output mappings, and the suppressed skip reason.
- 605861c: Allow exact `expiresAt` or relative `validForMinutes` expiry overrides when issuing coupon codes.
- 0e41a26: Add Courses types, the `courses` native app, `getCoursesBaseUrl`, and Courses SDK resource methods for authoring, videos, enrollments, playback and progress.
- ce32fe7: Add file upload inputs for forms: upload a file with `privateWarps.upload`, render file fields in warp-ui, and include uploaded file metadata on warp executions.
- Updated dependencies [e4fc6a1]
- Updated dependencies [760cc81]
- Updated dependencies [a858780]
- Updated dependencies [c2c5fc8]
- Updated dependencies [52ab73f]
- Updated dependencies [52ab73f]
- Updated dependencies [d30d874]
- Updated dependencies [20d1cea]
- Updated dependencies [d30d874]
- Updated dependencies [c7ab9bc]
- Updated dependencies [ef6f2b8]
- Updated dependencies [0e41a26]
- Updated dependencies [ce32fe7]
  - @joai/core@5.7.2

## 18.0.1

### Patch Changes

- fec6753: Start calendar OAuth connections through the authenticated API. The connect endpoint now returns the provider authorization URL, and the OAuth state is stored server-side instead of relying on a web session cookie.
- ef73914: Add the generic Challenge domain (challenges, versions, contexts, participations, submissions), the installable Challenges app entry and review queue, typed loyalty collection, and a consolidated route update that replaces the ordered place list and its challenge references atomically.
- aef451e: Add `exports.get(uuid)` so the export page loads through the SDK.
- 6381332: Add proposal view analytics types and a client method for the team proposal analytics endpoint.
- 37fbe91: Add batch/MHD tracking, receipt retry keys, explicit fulfillment and assembly lot inputs, and configured cart-line operations.
- ac7ae38: Add social post analytics types and insights sync.
- ac7ae38: Publish a scheduled social post immediately with publish-now.
- 65e7035: Add shareable update preview links. Updates carry a `previewToken` (private updates excluded), `updates.getShared(token)` fetches drafts anonymously, and `updateShareUrl()` builds the `documents.joai.ai/<locale>/updates/<token>` page URL.
- Updated dependencies [ef73914]
- Updated dependencies [6381332]
- Updated dependencies [0b04100]
- Updated dependencies [5104709]
- Updated dependencies [6381332]
- Updated dependencies [0808194]
- Updated dependencies [6381332]
- Updated dependencies [37fbe91]
- Updated dependencies [737dc80]
- Updated dependencies [ce81cbc]
- Updated dependencies [ac7ae38]
- Updated dependencies [ac7ae38]
- Updated dependencies [ac7ae38]
- Updated dependencies [65e7035]
- Updated dependencies [059d0dd]
  - @joai/core@5.7.1

## 18.0.0

### Minor Changes

- 63c1c85: Add a signed analytics identity for site trackers. `client.analytics.identity(siteKey)` returns a short-lived token bound to that site; the tracker sends it instead of a raw visitor id, so a site cannot claim to be someone else.
- 63c1c85: Funnel steps can carry a site. An `event` step with a `site` reads that site's tracker event instead of a product event, and `client.funnels.siteEvents(siteId)` lists the selectable events for the builder.

### Patch Changes

- 4b86fae: Make the sender agent optional for order notifications; without one the notification is sent as the team via platform mail.
- Updated dependencies [63c1c85]
- Updated dependencies [63c1c85]
- Updated dependencies [4c387c1]
  - @joai/core@5.7.0

## 17.0.0

### Major Changes

- 6521289: Replace `sites.listMine(team)` with `sites.list({ team, monthlyReport })`, hitting `GET /sites` like the other team-scoped list resources.

  `GET /sites/mine` still answers as a deprecated alias so installed SDK versions keep working; drop it once `@joai/sdk` 17 is everywhere.

### Patch Changes

- 1b1d54d: Add daily traffic series and top pages to site metrics, and anonymous first-party event tracking to the analytics resource.
- Updated dependencies [1b1d54d]
  - @joai/core@5.6.11

## 16.1.5

### Patch Changes

- d8b4cf3: Add `ids` and `perPage` params to `contacts.list()`.
- da4d6fe: Add email signature types and the integration method to save them.
- 5c63022: Return team places per provider and let place search/select target a provider.
- 0b8054e: Add the Routes primitive with route and stop types, route CRUD, stop management and stop reordering.
- Updated dependencies [2b0e004]
- Updated dependencies [da4d6fe]
- Updated dependencies [fdd4cc5]
- Updated dependencies [5c63022]
- Updated dependencies [0b8054e]
- Updated dependencies [3118936]
  - @joai/core@5.6.10

## 16.1.4

### Patch Changes

- 9808b72: Add event series support: `EventSeries` types and the `client.eventSeries` resource
  (`list`, `publicList`, `get`, `create`, `update`, `delete`). Updates now expose
  `kind`, `allDay`, `internal`, `seriesId`, `generated`, `cancelledAt` and `phase`,
  and accept those fields on create/update.
- Updated dependencies [9808b72]
  - @joai/core@5.6.9

## 16.1.3

### Patch Changes

- c1a6d3e: Add contact stage types and the `client.contactStages` resource: list, create, update, set a contact's stage, and read the stage funnel.
- aca2b0c: Add the `job` update type, job metadata helpers, and `jobsCount` stats.
- Updated dependencies [c1a6d3e]
- Updated dependencies [aca2b0c]
  - @joai/core@5.6.7

## 16.1.2

### Patch Changes

- 37396e6: Add ordered product sort specs so callers can combine availability, name and price (for example `availability:desc,name:asc`) while keeping legacy sort values working.

## 16.1.1

### Patch Changes

- 435bab7: Add explicit per-request cart-token support and remove URL-based cart-token matching.
- 435bab7: Allow guest reorders to send an order access token.
- f748acb: Add `hooks.rotateSecret` for rotating an inbound hook source secret.
- 4cc6649: Add shared volume pricing helpers for quantity discounts: tier lookup, discounted unit price, saving percentage, lowest price, tier ranges, and cart line re-pricing.
- Updated dependencies [435bab7]
- Updated dependencies [9398bcf]
- Updated dependencies [683a37c]
- Updated dependencies [021ac75]
  - @joai/core@5.6.6

## 16.1.0

### Minor Changes

- 5a0708b: Add optional product stock on creation, an order cancellation reason, a customer-scoped orders endpoint, and team site includes.

### Patch Changes

- Updated dependencies [5a0708b]
- Updated dependencies [4ec9465]
- Updated dependencies [4ec9465]
  - @joai/core@5.6.5

## 16.0.3

### Patch Changes

- 857bc56: Add `AgentTeam` type and `agents.listTeams()`, `agents.grantTeam()` and `agents.revokeTeam()` for agent team access grants.
- 3cbddd2: Resolve the public request origin from `x-forwarded-host`/`x-forwarded-proto` in the BFF proxy so same-origin mutations work behind nginx and Cloudflare.
- eca5ca2: Export `WEEKDAYS` and `Weekday` from core and reuse them in the SDK opening-hours helpers.
- ccb5146: Add customer approval order selection updates and structured approval changes.
- ca0f92f: Add a `skipCache` request option and a `client.skipCache` accessor whose reads bypass the GET cache and in-flight dedupe.
- 6e4e0df: `messages.pendingMediaImports()` takes a list of team slugs and fetches all of them in one request; items now include `team`.
- bf7f971: Add the pickup completion SDK method, shared pickup payment method type, and pickup reminder setting.
- 82f2bbf: Add `sites.transfer` to move a site to another team.
- 1116a58: Add optional `uptimePath` to sites.
- fe60779: Add subscription `items` (product name, quantity, media) and an optional `shop` filter on `subscriptions.list()`.
- 9ab2642: `warps.execute()` now returns the queued `WarpExecutionBackend` (status `pending`); executions include `result` and `error`.
- Updated dependencies [857bc56]
- Updated dependencies [2883999]
- Updated dependencies [f84fb5f]
- Updated dependencies [dfed8e5]
- Updated dependencies [eca5ca2]
- Updated dependencies [cc37430]
- Updated dependencies [ccb5146]
- Updated dependencies [ca0f92f]
- Updated dependencies [bf7f971]
- Updated dependencies [80a0d8b]
- Updated dependencies [1116a58]
- Updated dependencies [fe60779]
- Updated dependencies [9ab2642]
  - @joai/core@5.6.4

## 16.0.2

### Patch Changes

- 3f21d43: Allow merchants to add product variations while confirming an approval order.
- e4a1a05: Add an order approval preview for revised totals before confirmation.
- f8c84a8: Expose the public checkout shipping countries endpoint.
- 26f8a2a: Add brand-scoped agent settings methods and encode path segments in agent resource calls.
- Updated dependencies [7358c48]
- Updated dependencies [bdf68e1]
- Updated dependencies [c7f17ba]
- Updated dependencies [9465fc4]
  - @joai/core@5.6.3

## 16.0.1

### Patch Changes

- 16ae601: Add the perishable product meta flag used by withdrawal eligibility.
- Updated dependencies [d0a0a0c]
- Updated dependencies [a5fda81]
- Updated dependencies [ff16444]
- Updated dependencies [16ae601]
  - @joai/core@5.6.2

## 16.0.0

### Minor Changes

- 718a7a2: Add `PriceDisplay` (`exact` / `from`) to services and products, including `priceDisplay` on service and product types, responses, and create/update payloads.

### Patch Changes

- 288e04e: Share the HTTP cache across client instances via `cache.shared`, dedupe concurrent GET requests, and expose cache invalidation subscriptions.
- Updated dependencies [718a7a2]
  - @joai/core@5.6.0

## 15.0.0

### Minor Changes

- ee2c02e: Add configurable fetch credentials so cross-site storefronts can omit cookies while same-origin app flows keep the default.

### Patch Changes

- Updated dependencies [ee2c02e]
  - @joai/core@5.5.0

## 14.3.1

### Patch Changes

- f17ab8b: Add `stock` and `active` filters to the products list params.
- 9f3e808: Scope the configured `cartToken` header to cart and shop checkout requests.
- Updated dependencies [f17ab8b]
  - @joai/core@5.4.12

## 14.3.0

### Minor Changes

- f90ae87: Add reusable BFF primitives behind optional `@joai/sdk/bff` and `@joai/sdk/server` subpaths, plus `cartToken` support for hybrid guest carts.

## 14.2.0

### Minor Changes

- 5cbbb73: Add the generic app authorization-code + PKCE flow to `@joai/sdk`, move content-editor reauthentication to it, and route site admin login through the authorization-code callback instead of bearer fragments.

## 14.1.0

### Minor Changes

- 1658745: Add `JoAiClient.withTeam(team)` for immutable team-scoped clients and `messages.pendingMediaImports(team)` for fetching deferred inbound media imports.

### Patch Changes

- Updated dependencies [eebc9a0]
  - @joai/core@5.4.11

## 14.0.4

### Patch Changes

- 07c3bdc: Add form notification recipient emails as a private `notify` property on warp responses and create/update payloads.
- b1944d7: Add `sites.delete` to remove a site.
- 05d42bf: Add site uptime status, uptime types, the public uptime URL helper, `sites.uptime`, and the `uptime` opt-in on site update.
- db09b36: Add `endsAfter` and `endsBefore` filters to `updates.list`.
- Updated dependencies [07c3bdc]
- Updated dependencies [05d42bf]
  - @joai/core@5.4.10

## 14.0.3

### Patch Changes

- e3df615: Add `returns.withdraw` for the public EU withdrawal endpoint.
- Updated dependencies [86a6227]
  - @joai/core@5.4.9

## 14.0.2

### Patch Changes

- a81557a: Add `savePendingOrderReturn`, `readPendingOrderReturn` and `clearPendingOrderReturn` to guest commerce storage so shops can reopen the paid order after a payment gateway return.

## 14.0.1

### Patch Changes

- 2f9d053: Invalidate cached reads across client instances after a mutation.
- ee5f5f7: Allow `search` and a multi-value `status` list filter on the billing orders list.
- Updated dependencies [fc62610]
- Updated dependencies [ee5f5f7]
- Updated dependencies [7899719]
  - @joai/core@5.4.7

## 14.0.0

### Major Changes

- dab2e79: Add proposal stats and single-proposal admin lookups, including the `ProposalStats` type, shared team branding on `SharedProposal`, an optional `contact` on `ClientProposal`, and `proposals.stats` / `proposals.get` SDK methods. Proposal admin methods now rely on the team-scoped client (`createClient({ team })`) instead of taking a team argument per call, and `proposals.list` accepts `{ page, perPage }`.

### Patch Changes

- a85db8b: Bust order caches when returns change and returns caches when orders change.
- Updated dependencies [2ff31c7]
- Updated dependencies [eebe232]
- Updated dependencies [1f9de83]
- Updated dependencies [dab2e79]
- Updated dependencies [8ca1277]
  - @joai/core@5.4.6

## 13.1.3

### Patch Changes

- 95f6bd3: Add variation barcode and external references to core types and SDK. Sending `barcode: null` clears a variation barcode; omitting it keeps the current one.
- 850ceb9: Add team subscription stats (active, monthly recurring revenue, new and canceled this month) to core types and SDK.
- Updated dependencies [95f6bd3]
- Updated dependencies [850ceb9]
  - @joai/core@5.4.5

## 13.1.2

### Patch Changes

- 962d541: Add proposal update input and SDK method.
- Updated dependencies [77b4e8f]
- Updated dependencies [962d541]
  - @joai/core@5.4.4

## 13.1.1

### Patch Changes

- e4be378: Use hashid order item ids and seller team slug in commerce types.
- cedf75b: Add orders.listOwn for the buyer's own orders in a shop.
- Updated dependencies [e4be378]
- Updated dependencies [7b17069]
  - @joai/core@5.4.3

## 13.1.0

### Minor Changes

- 4be7917: Add label, price, availability, sort and locale filters to product listing, a product facets endpoint, and re-export the core types used by product consumers.

## 13.0.1

### Patch Changes

- Add team staff availability and booking methods for appointments.
- Updated dependencies [ce79d85]
  - @joai/core@5.4.1

## 13.0.0

### Minor Changes

- ba22a78: Ids for shipping rates, zones and sites are hashid strings. SDK id inputs accept the hashid strings (numeric types still compile but the API rejects numeric ids). Adds `siteTypeValues` and `SiteTypes`.

### Patch Changes

- Updated dependencies [1ab079f]
- Updated dependencies [ba22a78]
- Updated dependencies [74f7787]
  - @joai/core@5.4.0

## 12.1.2

### Patch Changes

- 1728fa8: Add server-computed proposal pricing for a selection with net, tax and gross per item and total in the proposal's price mode, including coupon discounts on the first recurring period. Add priceMode to proposals and a server-computed subtotal to proposal items.
- Updated dependencies [1728fa8]
  - @joai/core@5.3.7

## 12.1.1

### Patch Changes

- 4c17f0b: Accept an optional team slug when requesting an email magic link.
- Updated dependencies [4c17f0b]
- Updated dependencies [b3250a9]
  - @joai/core@5.3.6

## 12.1.0

### Minor Changes

- a71463d: Add native Analytics configuration types and an SDK resource for fetching allowed-domain configuration and generating tracker installation snippets.

### Patch Changes

- 05e15b6: Add authenticated hosted checkout creation for plans and product variations.
- 18af881: Allow optional send and scheduledAt on campaign create for one-step delivery.
- 27b38d0: Include freeShippingThreshold on public checkout shipping quotes.
- 85e3495: Add contacts.merge to absorb a duplicate contact into another.
- 6acb50d: Return `null` from `loyalty.getAccount` when a contact is not enrolled.
- 92888f9: Paginate products and services lists, add all=1 / listAll for a single full-catalog fetch, and expose products categories.
- 275d5ad: Add typed public proposal retrieval and confirmation methods.
- 896f911: Replace document/artifact response `password` with `hasPassword`. Share passwords stay hashed; clients keep plaintext only in-session to build one-time `?password=` auto-unlock links.
- f7cc5ad: Add a shared artifact page and `artifacts.getShared()` for client-facing delivery links.
- 344bd72: Add `sites.update` settings support, a shared `@joai/sites` package for themed hosts (resolution,
  session, SEO, revalidation and a client-safe editable helper), and export the content context so
  themes can build fallback-aware inline editing.
- 85e3495: Add social post insights, best-time schedule slots, and CRM social activity typing for Instagram loops.
- 1e415d0: Add team-scoped iCalendar feed types and API methods.
- 0fd46f0: Add template elements: `TemplateSpec` definition types with custom fonts, `parseTemplateJson`, `'template'` element type, project template input, team brand accent color, template-aware element SDK payloads, `elements.render`/`renderVariation` for test renders without saving, and helpers to turn template fields into a warp collect form (`toTemplateCollectWarp`, `fromTemplateCollectArgs`, `getTemplateValueErrors`, `mergeTemplateSpec`, `humanizeTemplateFieldKey`), field editing helpers (`addTemplateField`, `updateTemplateField`, `removeTemplateField`, `setTemplateSample`), `TEMPLATE_FIELD_TYPES` and neutral `TEMPLATE_STARTERS` (event, quote, stat, photo) using brand tokens only
- 27b38d0: Point warp registration sync at the alias endpoint so registry sync stays private to the publisher.
- Updated dependencies [18af881]
- Updated dependencies [5ce5dd5]
- Updated dependencies [a71463d]
- Updated dependencies [275d5ad]
- Updated dependencies [896f911]
- Updated dependencies [f7cc5ad]
- Updated dependencies [85e3495]
- Updated dependencies [1e415d0]
- Updated dependencies [0fd46f0]
  - @joai/core@5.3.5

## 12.0.4

### Patch Changes

- 7e0396d: Allow `updates.get` with an optional `team` query param so published updates (including those with `props.listed=false`) can be fetched publicly by id or slug.
- Updated dependencies [0b68716]
  - @joai/core@5.3.4

## 12.0.3

### Patch Changes

- 4cada3a: Add slug as a second identifier on Update (alongside hashid id).
- Updated dependencies [4cada3a]
  - @joai/core@5.3.3

## 12.0.2

### Patch Changes

- fafd5b8: `client.follows` now calls `follows` instead of `me/follows`.

## 12.0.1

### Patch Changes

- b6d9312: Add follows: generic `Follow` (followable type `team`), `FollowableType`, `FollowerType`, `FollowPayload` and `FollowListParams` types, the `follows` segment condition, the `follow_created`/`follow_deleted` automation triggers and `follow.created`/`follow.deleted` hook events in core, plus `client.follows` (`list`, `create`, `delete`) in the SDK.
- Updated dependencies [b6d9312]
  - @joai/core@5.3.2

## 12.0.0

### Minor Changes

- 39f893f: Add optional `marketingConsent`, `locale` and `sourceUrl` on `auth.confirmCode` to record a confirmed marketing consent on the user's team contact, and the `marketing_consent` segment condition type.

### Patch Changes

- Updated dependencies [39f893f]
  - @joai/core@5.3.0

## 11.0.0

### Minor Changes

- 89757fc: Add optional `installIds` on campaign create, update, and audience preview for targeting specific push installs (devices).

### Patch Changes

- Updated dependencies [89757fc]
  - @joai/core@5.2.0

## 10.0.0

### Major Changes

- b1eeedc: Add self-service account deletion: `client.users.delete()` deletes the signed-in account, `client.users.delete({ type: 'contact', team })` erases only the user's data at one business (`DeleteUserParams`). `UserPrivate.contacts` lists the businesses holding the user's data and `Contact.team` carries the team. Breaking: removed `client.users.deleteMe()` (email request flow); use `client.users.delete()`.

### Patch Changes

- Updated dependencies [b1eeedc]
  - @joai/core@5.1.0

## 9.0.3

### Patch Changes

- f404a6d: Skip the payment step for guest checkout orders that are already settled, such as orders fully discounted to zero by a coupon.
- 7ba4d46: Add `client.installs` for register, claim, and opt-out so apps can sync push subscriptions with JoAi Installs (locale, version, model, os meta).
- Updated dependencies [7ba4d46]
  - @joai/core@5.0.3

## 9.0.1

### Patch Changes

- f07edde: Add customer loyalty self-service (`join`, `getWallet`, `getWalletHistory`, `collect`) with types. `loyalty.getProgram({ team })` is the public / customer program view. Staff manage collect points through the existing `loyalty.updateProgram` (`settings.collect_points`). With a customer token, the public view's collect points also carry `collected` (current limit window), `collectedAt` and `nextAvailableAt`.

  Collect points can use a daily code (`codeRotation: 'daily'` in `settings.collect_points`): the API derives a new code every team day, so shared links stop working at midnight. The staff view `loyalty.getProgram()` (no `team`, same `GET loyalty/program` as before) returns `codeToday` and `codeValidUntil` on those points for signed-in team members; the public and customer views never do.

- 6318241: Add team member role-change support: `TeamMemberRole` permission, assignable team roles, and `TeamsResource.updateMemberRole`.
- 45f76aa: Send WhatsApp media-import uploads as multipart (`isJson: false`) so desktop Tauri fetch attaches the file.
- 20da627: Add `MessagesResource.attachMedia` and `MessagesResource.completeMediaImport` for message media endpoints.
- Updated dependencies [f07edde]
- Updated dependencies [b8f8fda]
- Updated dependencies [6318241]
  - @joai/core@5.0.1

## 9.0.0

### Patch Changes

- 42306a6: Keep public content cache entries coherent after content mutations.
- Updated dependencies [e578903]
- Updated dependencies [42306a6]
  - @joai/core@5.0.0

## 8.0.0

### Patch Changes

- Updated dependencies [6e2bd49]
  - @joai/core@4.16.0

## 7.0.8

### Patch Changes

- c28db19: Rename storefront meta to `shop.kiosk|stock|reorder.enabled`; add `orders.reorder` and shared recently-viewed helpers.
- Updated dependencies [c28db19]
  - @joai/core@4.15.7

## 7.0.7

### Patch Changes

- bae8ced: Support `clearPassword` on document update so empty password strings are not required to revoke share passwords.
- 644015f: Optional password protection for shared documents (query unlock, like vleap docs).
- d681f85: Paginate order lists via page and perPage query params.
- 7c8a760: Move API validation error helpers to @joai/core http; format Abholzeit in 24h locale and surface place-order validation messages in guest checkout.
- f929cb4: Load shipping carriers from the API; fulfillment create/update takes carrierCode + trackingNumber only (API builds tracking URLs).
- 949ebcd: Add team tax classes for mixed VAT rates on products, services, and order line snapshots.
- Updated dependencies [644015f]
- Updated dependencies [4eb38c8]
- Updated dependencies [102848f]
- Updated dependencies [196b39b]
- Updated dependencies [7c8a760]
- Updated dependencies [e68ca40]
- Updated dependencies [f929cb4]
- Updated dependencies [949ebcd]
- Updated dependencies [fd5ad19]
  - @joai/core@4.15.6

## 7.0.6

### Patch Changes

- d57b4bb: Address and fulfillment location IDs are hashid strings in API payloads (breaking for numeric clients).
- 6825618: Book pickup appointments at checkout via scheduledAt/serviceSlug; expose the linked appointment as order.meeting (canonical Meeting resource). formatPickupSlotLabel requires locale and timeZone.
- Updated dependencies [39b99d9]
- Updated dependencies [d57b4bb]
- Updated dependencies [6825618]
  - @joai/core@4.15.5

## 7.0.5

### Patch Changes

- ac148df: Add document share (slug, isPublic, url) and archive (archivedAt) fields; update flags and list filters.
- 02c80a9: Add `cartPayableTotal` and `guestCartAmounts` so storefronts derive subtotal, coupon discount, and payable total from a guest cart + validated coupon preview in one step.
- e724bb5: Support scope/priority/dueToday/tag filters on items.list for agent-assigned vs full-board listing.
- Updated dependencies [ac148df]
- Updated dependencies [1b9f16b]
- Updated dependencies [02c80a9]
- Updated dependencies [8e7d3a6]
- Updated dependencies [b6337ec]
- Updated dependencies [f9fdd6f]
- Updated dependencies [f22a356]
- Updated dependencies [17159d6]
  - @joai/core@4.15.4

## 7.0.4

### Patch Changes

- 3368b79: Add guest coupon validate/revalidate helpers (zero-discount never applied).

## 7.0.3

### Patch Changes

- 5f4e283: Add optional `locale` to `createClient` / `JoAiClientConfig` so storefronts send `Accept-Language` for localized API validation messages.

## 7.0.1

### Patch Changes

- 046ce9b: Add guest checkout coupon validation endpoint to the commerce SDK.
- 22d43d3: Add coupon redemptionCount, order filters object, and team order revenue stats (paid / outstanding / canceled).
- 22d43d3: Pass team slug when applying cart coupons so storefront checkout scopes codes to the shop.
- f442d86: Add updates.get(id) for fetching a single update by hashid.
- Updated dependencies [22d43d3]
- Updated dependencies [cdbe657]
- Updated dependencies [8a2c428]
  - @joai/core@4.15.1

## 7.0.0

### Patch Changes

- 6fb455b: Appointment booking accepts `contactIds` (multiple CRM contacts). Meeting payloads expose `contacts` instead of a singular `contact`.
- Updated dependencies [6fb455b]
- Updated dependencies [1d1edf6]
  - @joai/core@4.15.0

## 6.0.0

### Minor Changes

- 3e78ed4: Add `SiteType` (`undefined` | `shop`), require `Site.type`, expose optional `Order.site`, and add order status helpers. SDK sites create/update accept the type; guest helpers build shop return URLs with order access tokens.

### Patch Changes

- Updated dependencies [3e78ed4]
- Updated dependencies [1b36d89]
  - @joai/core@4.14.0

## 5.0.0

### Minor Changes

- 0d2867f: Publish commerce order types (`OrderStatus` with confirmed/processing/shipped/returned, `OrderPriceMode`) from `@joai/core`, and stop the SDK from inlining a second copy of `@joai/core` into its `.d.ts`. The SDK now depends on `@joai/core` and re-exports `Order` / `OrderStatus` so shopfronts share one type surface.

### Patch Changes

- Updated dependencies [0d2867f]
  - @joai/core@4.13.0

## 4.8.0

### Minor Changes

- 7631d3f: Add guest checkout helpers (`createGuestCheckoutSnapshot`, `placeGuestCheckoutOrder`, storage/draft utilities) and send `X-Team` from `OrdersResource.create` so shopfronts can place guest orders without reimplementing validation, snapshot, and pay flow.

## 4.7.0

### Minor Changes

- 13299e5: Add Automations API: lifecycle drips (`wait` → `send_email` → `halt`) with prop/segment/manual triggers, enrollments, run, retry, delete, and audience preview — sends via `joai-contact-message-send` like campaigns.
- d3d7d30: Support `limit`, `upcoming`, and `past` on `updates.list`, mapping to Spatie `filter[upcoming]` / `filter[past]`.

## 4.6.0

### Minor Changes

- ac4c8b3: Add artifact document blocks and media files, plus a metrics query resource.
- da8c358: Add campaign recipient listing and retry support: `CampaignRecipient` types plus `campaigns.recipients()` and `campaigns.retry()`.
- 26fd1e3: Add contact relations: `ContactRelation` types (with notes) plus `contacts.listRelations()`, `contacts.createRelation()`, `contacts.updateRelation()`, and `contacts.deleteRelation()`.
- a1d675a: Add an optional invoice contact to orders and expose it when creating or updating orders.
- 27bd2c1: Support multiple Sites per team with `slug` and optional `brandSlug`. Create a site without a brand via `sites.create(team, slug)`.
- 8e6582e: Sites Phase 2: brandless create, slim resolve, contact/metrics, monthly report via scheduled job (not Tasks).

## 4.5.0

### Minor Changes

- 5e9a007: Add Artifacts native app (`artifacts`) with shared types and SDK resource for client deliverables.
- 21b1888: Support custom order line items — `type: "custom"` with optional `name` and `unitPrice` (cents) on order create, and nullable `OrderItem.id` for custom lines.

## 4.3.0

### Minor Changes

- 51369b2: Support optional cancellation reason on meetings.cancel.
- 3dfcfa3: Complete merchant shipping SDK coverage and camelCase commerce types for zones, rates, and fulfillment locations.

### Patch Changes

- 73b4f01: Add versioned team content types and SDK support for creating, editing, publishing, restoring, and consuming public content.
- 4b5204a: Pass optional guest order access token through billing.payOrder.

## 4.2.3

### Patch Changes

- 7491b8b: Use native Tauri fetch for desktop API calls and fix auth redirect handling for joai:// URLs.
- b78644a: Add `aiGenerated` flag to media types and SDK upload/update payloads.

## 4.2.2

### Patch Changes

- 7c7309d: Add shared GuestBuyer type and export PlaceCheckoutOrderRequest; harden guest order-access storage.

## 4.2.1

### Patch Changes

- 72bb334: Unify permission presets on the API, expose team access catalog/config endpoints, consume backend-computed access in the PWA, and extend MCP preset rules for member, wallet, and swarm capabilities.

## 4.2.0

### Minor Changes

- d394d00: Align commerce types with the API and fold billing addresses into the generic addresses resource.
- a672666: Split address types into `core/src/address/`, SDK `client.addresses`, and API `Domain/Address`. Commerce keeps checkout, fulfillment, shipping, and returns.
- 0540e15: Add guest checkout draft and order-access storage helpers for storefront integrations.
- 426d922: Add storefront portal session helpers for callback validation, token exchange, and navigation.
- a672666: Unify guest order access on canonical order endpoints, embed linked subscriptions on order show, and list shopper subscriptions via `GET /subscriptions` without `X-Team`.

### Patch Changes

- a672666: Add checkout.placeOrder for one-step storefront checkout.
- d394d00: Send service descriptions as strings when creating or updating a service.
- a672666: Add confirmCode for store sign-in OTP verification.

## 4.1.0

### Minor Changes

- 34f6b26: Add access to dismissed push notification keys for native notification reconciliation.

### Patch Changes

- 670b9a5: Add the canonical native-app registry and typed team app settings. Publish the SDK alongside the updated shared team contract.

## 4.0.0

### Major Changes

- a02bbac: Align KV entry listing with the API's page-based pagination contract, replacing the cursor and `last` parameters with `page` and `perPage`.

## 3.0.0

### Major Changes

- b23cc1f: Replace the legacy agent-store KV contract with team-scoped KV fields and entries.

## 2.3.0

### Minor Changes

- 192d42c: Add appointment booking capacity and party-size support.

### Patch Changes

- 0b5abd1: Type all `BillingResource` provider params as the `PaymentProvider` union instead of `string`, and make `payOrder` provider optional so the backend resolves the default provider.

## 2.2.0

### Minor Changes

- cd60637: Unify webhooks into a single Hook primitive. A webhook is now a Hook with source `web` (name/url/headers/verifySsl/timeout/maxRetries/description). Hooks are team-scoped at `/hooks` (agent via `?agent=`). `Hook.id` is now a hashid. Removed the standalone `WebhooksResource` and `Webhook` core types — use `HooksResource` for both internal event hooks and web hooks.

## 2.1.0

### Minor Changes

- 4da4c5e: Add native "waiting on" contact state: `nextFollowUpAt`/`followUpNote` fields on Contact, `waitingOn`/`overdue` filters on contacts list, and a `waiting_on` segment condition
- a0b0be0: Add typed managed consent data and form execution context for CRM-backed double opt-in forms.
- 9a9c6f6: Replace the legacy `@vleap/media-library-pro` upload flow with native `/v1/media` uploads. Remove `MediaResource.uploadTeam`; media is uploaded via `MediaResource.upload` (team library) and referenced by media ID in model payloads (`string[]` for most models, `AttachedMedia[]` for skills). Remove the legacy `MediaLibraryItems` type from core (the `{uuid: MediaLibraryAttributes}` map) and switch `UpdateCreatePayload.media` to `string[]`.
- 0367db5: Add an optional `aspect` (MediaAspectRatio) to `MediaResource.upload` so the media uploader can declare a fixed crop ratio that the backend enforces.
- 3742fd6: Add native team place selection (`team.place`, `PUT /v1/teams/{teamSlug}/place`) and appointment availability synchronization that reads the selected place as its source.

### Patch Changes

- 16b999e: Add `buildSecret` option to `JoAiClientConfig`; when set, the client sends an `X-Build-Secret` header so static builds bypass the API rate limiter
- 9d295b1: Add `MediaResource.get` to fetch a single media item by id, and `MediaResource.download` to fetch its stored bytes as a File, enabling in-place re-editing of existing images.
- e2135e4: Make `MediaResource` team handling coherent with the rest of the SDK: `list`, `delete`, `update`, and `updateTags` now send the team via the `X-Team` header instead of a `teams/{team}` path prefix, matching the header-based media API.
- 782a302: Type `payOrder`, `paymentAccount` and `createPaymentAccountOnboarding` provider params as the `PaymentProvider` union and make `payOrder` provider optional (backend resolves the default provider).
- 49a220e: Add public form results support: new `privateWarps.results()` SDK method for the public submissions endpoint, and a `publicResults` extras flag on forms to enable a public live results page (with an embeddable variant).

## 2.0.0

### Major Changes

- 83aec0a: CartsResource.add now takes an options object for fresh/configuration instead of positional args

### Minor Changes

- 8009b32: CartsResource.get accepts an optional provider to floor the cart total at the provider minimum
- aac2ad9: Add team-scoped payouts: `TeamPayout`, `TeamPayoutAddress` types, `store.payouts`, `store.requestPayout`, `store.payoutAddress`, `store.updatePayoutAddress`, and `availableCents` on `TeamEarningsBalance`. Remove legacy user-level payout methods from `UsersResource`.
- 30164a9: Campaign WhatsApp template approvals: add `pending`/`approved`/`rejected` campaign statuses, a nested `approval` block on campaigns (`language`, `category`, `placeholders`, `templateParams`, `externalStatus`, `rejectionReason`), and `submitForApproval`/`refreshApproval`/`update` SDK methods.

### Patch Changes

- 1444797: Add support for removing an applied cart coupon.
- b54b090: Extend media.upload to accept a hosted fileUrl (with optional fileName/mimeType) in addition to raw file bytes, so callers can reference already-hosted assets without multipart.
- b6c4113: Add `restrictedItems` to the coupon create/update payload and a `get(id)` method for loading a single coupon.

## 1.4.1

### Patch Changes

- 4efde39: Unify team and coupon listing: merge `listPublic`/`getPublic` into `list`/`get` hitting the single combined endpoints.
- b6bf52a: Unify updates listing: merge `listPublic` into `list` hitting the single `GET /updates` endpoint.

## 1.4.0

### Minor Changes

- 24461e0: Add team and active filters to the public updates endpoint so the store can show a team's active deals and events

## 1.3.0

### Minor Changes

- d76ca7b: Add a generic `TagsResource` (`client.tags.list(type)` / `client.tags.create(name, type)`) for team-scoped tag management, using the new shared `Tag`/`TagType` types from `@joai/core`. Remove `contacts.tags()`/`segments.tags()`.

## 1.2.0

### Minor Changes

- 74fc16f: Add campaigns resource (list, create, send) with campaign types.
- ef0effe: Add CouponCondition union type (`none` | `onetime-use` | `previous-purchase`) and use it on `Coupon.condition` and `CouponPayload.condition` instead of a raw number.
- e372174: Add segments resource — reusable audiences built from conditions, with a live count endpoint.

### Patch Changes

- 120ed1c: Add contact marketing opt-out field and campaigns delete support.

## 1.1.0

### Minor Changes

- 559c435: Add the typed loyalty stamp response and SDK action.
- b4262e6: Add `WarpsResource.executions(identifier, page, perPage)` returning a paginated list of warp submissions.

### Patch Changes

- c659d8d: Align `updateMeta` value type to `unknown` for generic backend contract
- ddfb611: Support assigning team logo and cover from uploaded media.
- ff4768e: Add `form` flag to warps to distinguish forms from regular warps.
- e2985ad: Add `link` to `WarpBackend` so form smart-link scan history is available; charts can plot submissions and scans together.
- 5b13ded: Add `store` flag and `executions` to warps, a `store`/`form` filter on the warp list, an `install` action to copy published forms into a team, and include published forms in the store catalog (`billing/catalog`) alongside blueprints and agents. Warp create/update now support brand-less forms (`form`/`store`, nullable `brand`).

## 1.0.1

### Patch Changes

- e5196a8: Align SDK resource paths and HTTP methods with the versioned public API and rename public billable entity metadata from `marketplace` to `store`.

## 1.0.0

### Major Changes

- bc469ef: Replace the team-scoped loyalty program lookup with an optional team query on the shared program endpoint.

### Minor Changes

- bc469ef: Add team-scoped public loyalty program lookup and reward creation timestamps.

### Patch Changes

- 141f4f3: Fix paginated loyalty members and remove the obsolete pass wallet URL field.
- 4e8d9af: Invalidate cached resource collections throughout mutations to prevent stale real-time reloads.
- 839aa30: Fix pass API paths and expose the public loyalty benefit data used by the wallet page.

## 0.20.0

### Minor Changes

- 5b1750e: Add `listRampProviders` method to WalletsResource. Fix `delete` and `sort` return types to use `AgentPrivate`.
- 5b1750e: Add `updateAgentEmailHandle` and `generateAgentEmailHandle` methods to `IntegrationsResource`
- 0d0af03: Add `update` method to integrations resource, typed `IntegrationMeta` with email fields, replace `generateEmailHandle`/`updateEmailHandle` with `setupEmail`/`deleteEmail`
- fab6683: - Add `emails` field to `TeamMutationPayload` for inviting members during team creation
  - Fix `wallets.store()` return type from `Record<string, unknown>` to `AgentPrivate`
- 9540a3f: Add `notification` extras type to WarpExtras and expose `extras` in brand warp create/update SDK methods.

### Patch Changes

- 833ef48: Add `contactPropertyMaskWarp` team meta field and `ContactPropertyMask` component for rendering custom contact property forms defined by private warps.
- be307a2: Fix store resource listing by using team-scoped SDK clients.
- 51aec5e: Fix updateTagline and updateDescription to use PATCH teams/{team} instead of obsolete POST teams/{team}/update
- 6196421: Add copyright field to media resource (upload, updateTeamMedia)
- 5b1750e: Add toggleReaction method to MessagesResource

## 0.19.1

### Patch Changes

- f559c90: Rename `UpdateType` value `update` to `news`. The type union is now `'deal' | 'event' | 'news'`.

## 0.19.0

### Minor Changes

- 7c5a79c: Add storeFeedback to MessagesResource, and connectDeviceCalendar, pushCalendarEvents, confirmDevicePush, updateEmailHandle, generateEmailHandle, getSecretStatus, setSecret, clearSecret to IntegrationsResource
- 7c5a79c: Add final batch of SDK resources and methods, migrate all remaining api.ts files

  - **New**: `ApiTokensResource` (`client.apiTokens`)
  - **New**: `CharactersResource` (`client.characters`)
  - **New**: `DeskResource` (`client.desk`)
  - **New**: `ElementsResource` (`client.elements`)
  - **New**: `EntitiesResource` (`client.entities`)
  - **New**: `McpResource` (`client.mcp`)
  - **WarpsResource**: extend with brand, team-brand, brand-warp, schema methods; use richer list options and `WarpBackend`/`BrandBackend` types
  - **BillingResource**: add `cancelSubscription`, `resumeSubscription`
  - **StoreResource**: add `priceTiers`, `purchase`
  - **TeamsResource**: add `getPublic`, `delete`, `updateDescription`, `updateTagline`, `inviteMember`, `removeMember`, `listMembers`, `usage`, `featureUsage`, `aiCosts`, `topupFinalize`

  All 19 remaining `app/features/*/api.ts` files deleted — consumers updated to use `useAppClient()` + SDK.

- 72bd241: Add missing SDK resource methods and eliminate raw client.http calls

  - **ContractsResource**: add `uploadAbi`, `uploadCode`, `getCode`, `prepareVerification`, `submitVerification`
  - **BlueprintsResource**: extend `list` with `locale`, `verified`, `team` params; extend `get` with optional `team` param
  - **FlowsResource**: add `create`, `update`, `delete`; extend `list` with `team` param
  - **DocumentsResource**: add `uploadFile` for file-based document creation
  - **AgentsResource**: add `getPrivate` for full `AgentPrivate` response

  All consumers in the main app updated to use SDK methods instead of raw `client.http.*` calls.

- 7c5a79c: Add variation/relation/volume-price methods to ProductsResource, add ShopResource with earnings/commissions/balance, add create/update/delete/list(with filters) to RoomsResource, add brands() to SitesResource, fix SitesResource.update to accept siteId (number), extend ProductsResource.update/create with additional fields

### Patch Changes

- 83ee8c6: Expose native auth login helpers that return the authenticated user and API token, and refresh CSRF tokens from the API root when using versioned SDK clients.

## 0.18.0

### Minor Changes

- 9f87e85: Use dot notation for UserSettings keys (payout.address, payout.chain, active.team, voice.playback-mode, withdrawal.waiver.accepted-at). Add UsersResource to SDK and migrate all user-related API calls (me, email, affiliates, earnings, payouts, preferences) from standalone api.ts functions to client.users.\*. Add UserPreferenceKey type to core. Add verifyWallet to AuthResource.
- 0218798: Extend SDK resources with missing API methods:

  - **GoalsResource**: added `delete`
  - **ItemsResource**: added `sort`
  - **SkillsResource**: added `list`, `create`, `update`, `delete`, `toggle`, `parseFile`, `importSkill`, `exportSkill`
  - **AgentsResource**: added `create`, `update`, `delete`, `updatePassword`, `storePassword`, `updateSetting`, `updateMeta`, `publish`, `unpublish`, `moveToTeam`, `getActions`, `provisionPhone`
  - **BlueprintsResource**: added `create`, `assemble`
  - **DocumentsResource**: added `trainFromUrl`

  Also exported previously unexported resources: `AgentsResource`, `DocumentsResource`, `GoalsResource`, `ItemsResource`, `RemindersResource`, `TeamsResource`.

- 5732891: Add loyalty SDK types and resource: loyalty program config, rewards catalog, VIP tiers, promotions, customer accounts, earn/redeem/adjust, and transaction history
- 0218798: Add new SDK resources for all unmapped API domains:

  - **AlertsResource**: `list`, `delete`, `toggle`
  - **CardsResource**: `list`, `create`, `update`, `delete`, `toggle`
  - **ChangelogResource**: `get`, `subscribe`
  - **ContractsResource**: `list`, `get`, `create`, `update`, `delete`, `deploy`, `setAddress`, `resetAddress`, `listVersions`
  - **CortexResource**: `execute`, `actionCallback`
  - **InquiriesResource**: `create`
  - **IntegrationsResource**: `list`, `delete`, `toggle`, `storeBot`, `getBot`, `storeWhatsAppEmbeddedSignup`, `reconfigureWhatsAppWebhook`, `getXStatus`, `setupX`, `getCalendarStatus`, `syncCalendar`, `deleteCalendar`, `getEmbedStatus`, `setupEmbed`
  - **IntentsResource**: `getUnseen`
  - **McpResource**: `listToolCalls`
  - **MessagesResource**: `list`, `search`, `delete`, `pendingApprovals`, `generateAudio`
  - **MissionsResource**: `list`, `get`, `create`, `cancel`, `pause`, `resume`
  - **NotificationsResource**: `list`, `getUnread`, `getSettings`, `updateSettings`, `getAgentSettings`, `toggleAgent`
  - **OfficeResource**: `getSnapshot`
  - **PeermeResource**: `getEntity`, `getProposals`, `getProposal`
  - **PersonaResource**: `recordAnswer`, `dismiss`
  - **ProjectsResource**: `list`, `get`, `update`, `orchestrate`, `assist`, `delete`, `produce`, `exportProject`
  - **ShortcutsResource**: `list`, `create`, `update`, `delete`
  - **StatsResource**: `getGamification`
  - **SwarmsResource**: `listSwarms`, `listAgents`, `storeProposal`, `finalizeProposal`, `finalizeSignature`, `finalizeExecution`
  - **TasksResource**: `list`, `create`, `delete`, `toggle`
  - **UpgradesResource**: `listPendingByTeam`, `listPendingByAgent`, `get`, `accept`, `reject`, `propose`
  - **VoiceResource**: `transcribe`
  - **WalletsResource**: `store`, `delete`, `sort`, `getProviders`
  - **WebhooksResource**: `list`, `create`, `update`, `delete`

- 0218798: Add 22 new SDK resources: alerts, cards, changelog, contracts, inquiries, integrations, intents, messages, missions, notifications, office, persona, projects, shortcuts, stats, swarms, tasks, upgrades, voice, wallets, webhooks

  Merge CortexResource.execute into AgentsResource.execute (richer signature with audio, media, ghost, context). Add actionCallback to AgentsResource. Delete CortexResource.

  Delete McpResource (tool calls not needed as standalone resource).

  Rename `ProductConfiguration` type to `Configuration` (used across billing, appointments, meetings).

  Move `Upgrade`, `UpgradeStatus`, `UpgradeSourceType` types from SDK to core package.

### Patch Changes

- 6003887: Add tags parameter to ProductsResource create() and update()
- 4f7b10a: Add SDK methods and shared typing for team media listing, upload, delete, and tag updates.
- 0218798: Allow appointment request updates to include configuration values.
- 5c62e11: Add internal webhook trigger types and SDK methods.
- abfee58: Expose authenticated API token creation through the SDK auth resource.
- 0218798: Restore appointment booking configuration on booking and meeting payloads.
- 6a33dce: Keep billing checkout endpoints on the billing SDK resource with explicit method names and shared backend response types.
- d35013a: Add team media optimized/original URL metadata, HD upload option, and media rename support.
- 0acd229: Rename team media update methods to clearly target media instead of teams.
- 6073c0a: Add generic team create and update SDK methods for profile, tags, features, and metadata.
- 0218798: Use typed order context payloads for kiosk table orders.
- 30704fa: Add order settlement fields and payment account onboarding APIs to SDK and core billing types.
- 0218798: Add a generic payment-account update API method.

## 0.17.2

### Patch Changes

- d64fdec: Fix the public updates response type to match the API runtime response.

## 0.17.1

### Patch Changes

- d555138: Add a team setting update helper.

## 0.17.0

### Minor Changes

- e1ea663: Add page param to contacts.list(), add contactId filter to memories.list() and memories.add(), add update to MemoriesResource

### Patch Changes

- f90aa6d: Add typed update relation parameters for listing updates with related resources, and SDK helpers for team logo and cover image updates.

## 0.16.0

### Minor Changes

- 27b455b: Add flexible appointment opening-hours formatting helpers.
- 4679037: Add SDK methods for link stats and link variation management.

## 0.15.1

### Patch Changes

- 5fe061c: Fix: remove `v1/` prefix from contacts, meetings, and updates resource paths — the SDK base URL already includes `/v1`

## 0.15.0

### Minor Changes

- db601ad: Add `getTeamPolicy()` method to `AppointmentsResource` for fetching appointment policy by team slug (no agent UUID needed)
- 81b25f4: Add `stats()` method to `UpdatesResource` for fetching update statistics

## 0.14.0

### Minor Changes

- 5606a69: Add `public` support for brands: `BackendWarpBrand.isPublic`, `WarpsResource.update` accepts `public`, `WarpResponseData.brand.isPublic`
- 5f5d793: Add optional `tags` filter param to `TeamsResource.listPublic()`
- 53b9fde: Add `teams.get(slug)` method to look up team branding by slug without requiring a Site
- 1f8e0d7: Add optional currentUrl parameter to warps() method

### Patch Changes

- ca046e5: Add typed media uploads and cart/order product configuration payloads to the SDK.

## 0.13.0

### Minor Changes

- 4a9debc: Add AppointmentsResource with full booking lifecycle (policy, availability, book, reschedule, cancel, requests) and AppointmentSlot/AppointmentPolicy/AppointmentBooking/AppointmentRequest types.
- 0d6feb0: Add AuthResource with sendCode(), verify(), and me() methods for store auth flow
  Add team param to ProductsResource.list()
  Add list(team) and get(id) methods to OrdersResource
- 5d0cfcf: Add CartsResource with get/add/remove/updateQuantity/clear methods and Cart/CartItem types.

### Patch Changes

- 00908f6: Export WarpResponseData and WarpsResource types from SDK

## 0.12.0

### Minor Changes

- b46bda2: Add VolumePrice type, id/order to ProductVariation, settings/volumePrices to Product, paymentUrl to Order. Remove OrderItem type, inline items in create().

## 0.11.1

### Patch Changes

- b5f2fee: Add Forms URL config, localize() helper, use TranslatableValue type in SDK
- aa86f18: Add optional notes field to OrdersResource.create

## 0.11.0

### Minor Changes

- 1fb303f: Replace custom ProductItem type with Product from @joai/core. Remove id and price from Product response type. Use TranslatableValue for name fields.

## 0.10.1

### Patch Changes

- c8350b2: Add localize() helper, use TranslatableValue type in SDK products resource

## 0.10.0

### Minor Changes

- b773201: Add `agent` parameter to WarpsResource.create() and new WarpsResource.update() method. This allows assigning a specific agent to execute a private warp.

## 0.9.1

### Patch Changes

- 30da1ed: Add `patch` HTTP method to IHttpService interface and implementations

## 0.9.0

### Minor Changes

- 5811593: Add SubscriptionsResource with list, get, cancel, resume methods

### Patch Changes

- 984b5c8: Add `execute` method to `WarpsResource` for executing warps by identifier.

## 0.8.1

### Patch Changes

- 53ea12f: Fix ProductsResource.list() return type — response.data.data is now properly typed as ProductItem[]

## 0.8.0

### Minor Changes

- 66c1486: Add ProductsResource with full CRUD (list, get, create, update, delete) for the /v1/products endpoint

## 0.7.0

### Minor Changes

- fb5f3c7: Add Update types and SDK resource for publishing deals, events, and news updates on branded websites

## 0.6.0

### Minor Changes

- 41200d1: Add store primitive (time-series data tracking) types and StoresResource to the SDK, plus in-memory caching layer (CachedHttpService) with configurable per-resource TTLs and automatic cache busting on mutations

## 0.5.0

### Minor Changes

- a32f5fc: Add full CRUD methods to DocumentsResource: list, create (with blueprint support), get, update, delete
- fcb4b29: Add AggregatedRoute type for multi-module site route aggregation. Add modules support to SDK SitesResource.update(). Make SDK SitesResource.resolve() accept optional brandSlug for team-only lookup.

## 0.4.0

### Minor Changes

- 66196ca: feat: add WarpsResource with full CRUD (list, show, create, destroy)
- 66196ca: feat: add authKey config option for X-Agent-Auth-Key header support

### Patch Changes

- 66196ca: fix: rename authKey config option to agentAuthKey for clarity

## 0.3.0

### Minor Changes

- 066826c: Add `blueprints.list()` to SDK

  `BlueprintsResource.list()` fetches all public blueprints.

- 3c8162e: Add `ingestions.list()` to SDK

  `IngestionsResource.list()` fetches public ingestions with optional `page` and `size` params.

### Patch Changes

- a9933e0: Add team invite command

  `client.teams.invite(teamSlug, { email, role })` added to the SDK.

  `joai teams invite` added to the CLI — prompts for email and role interactively, or accepts `--email` and `--role` flags.

## 0.2.0

### Minor Changes

- 352370e: Initial release of `@joai/cli`, `@joai/sdk`, and `@joai/core`.

  `@joai/sdk` is the JoAi public API SDK — a fully typed client for building integrations with your AI agents.

  ```ts
  import { createClient } from '@joai/sdk'

  const client = createClient({ apiToken: 'your-token', team: 'my-team' })

  const contacts = await client.contacts.list()
  await client.memories.add({ content: 'User prefers dark mode' })
  await client.agents.execute(agentUuid, { room: roomId, message: 'Summarise my week' })
  ```

  `@joai/cli` is the JoAi command-line interface — authenticate, manage teams/agents/rooms, send messages, and stream responses directly from the terminal.

  ```
  npm install -g @joai/cli
  joai login
  joai teams use my-team
  joai ask "What's on my agenda today?"
  joai chat
  ```

  `@joai/core` provides shared types, the HTTP service abstraction, and environment config/URL helpers used across JoAi packages.
