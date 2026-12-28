use joai_sdk::types::{
    ChallengeRecord, CourseRecord, Product, ProductVariation, ProposalItem, TeamPrivate,
};
use serde_json::json;

#[test]
fn team_private_accepts_numeric_plan_fields_and_empty_php_arrays() {
    let team: TeamPrivate = serde_json::from_value(json!({
        "slug": "demo",
        "name": "Demo",
        "subscription": {
            "plan": {
                "price": 0,
                "priceDisplay": 0,
                "limits": {"team-members": 1, "workspace-storage": 52428800}
            }
        },
        "meta": {"settings": [], "branding": []},
        "branding": [],
        "access": {"nativeApps": {"staff": true, "scan": false}}
    }))
    .unwrap();

    assert_eq!(team.subscription.plan.price_display, 0.0);
    assert_eq!(team.subscription.plan.limits.team_members, Some(1.0));
    assert_eq!(
        team.subscription.plan.limits.workspace_storage,
        Some(52428800.0)
    );
    assert!(team.can_access_native_app("staff"));
    assert!(!team.can_access_native_app("scan"));
}

#[test]
fn challenge_and_course_records_accept_empty_settings_arrays() {
    let challenge: ChallengeRecord = serde_json::from_value(json!({
        "id": "c1",
        "slug": "quiz",
        "status": "published",
        "settings": []
    }))
    .unwrap();
    let course: CourseRecord = serde_json::from_value(json!({
        "id": "k1",
        "slug": "course",
        "status": "published",
        "settings": [],
        "products": []
    }))
    .unwrap();

    assert_eq!(challenge.slug, "quiz");
    assert!(challenge.settings.is_none());
    assert_eq!(course.slug, "course");
    assert!(course.settings.is_none());
}

#[test]
fn products_accept_empty_translation_arrays_and_media_custom_properties() {
    let product: Product = serde_json::from_value(json!({
        "slug": "bread",
        "name": {"de": "Brot"},
        "unit": [],
        "description": {"de": "Frisch"},
        "media": [{
            "id": "m1",
            "name": "brot",
            "mime": "image/png",
            "url": "https://example.test/brot.png",
            "library": {"uuid": "u1", "order": 1, "name": "brot", "custom_properties": []}
        }],
        "variations": [{
            "id": "v1",
            "sku": "bread-1",
            "name": {"de": "Brot"},
            "description": [],
            "price": 399,
            "settings": []
        }]
    }))
    .unwrap();

    assert!(product.unit.is_none());
    assert_eq!(product.description.unwrap()["de"], "Frisch");
    assert!(
        product.media.unwrap()[0]
            .library
            .custom_properties
            .is_empty()
    );
    let variation: &ProductVariation = &product.variations[0];
    assert!(variation.description.is_none());
    assert!(variation.settings.is_none());
}

#[test]
fn proposal_item_reads_dependency_hash_id() {
    let item: ProposalItem = serde_json::from_value(json!({
        "id": "item_1",
        "requiresItemId": "item_2"
    }))
    .unwrap();

    assert_eq!(item.requires_item_id.as_deref(), Some("item_2"));
}
