//! ============================================================================
//! analytics/src/routes/catalog.rs
//!
//! Enterprise B2B Product Catalog & Inventory Domain Routes:
//! - 3D CAD/STEP Asset Conversion, Multi-Format Meshes & LOD Generators
//! - Neural Radiance Field (NeRF) Synthetic Photogrammetry Renders
//! - Automated Vision AI & NLP Product Tagging Engines
//! - Dynamic Hierarchical Categorization & Tag Assignment Rules
//! - Vector Semantic Product Search & Embeddings Index Management
//! - Real-Time Affinity-Based B2B Cross-Sell & Upsell Recommenders
//! - Personalized Customer-Specific Catalogs & Buyer-Group Dynamic Indices
//! - Autonomous Table Partitioning Engines for Multi-Tenant Isolation
//!
//! Complies strictly with Multi-Tenant Row-Level Security (RLS) and ABAC policies.
//! ============================================================================

use actix_web::web;
use platform::middleware::RequirePermission;
use crate::handlers::catalog_handlers::*;

/// Configures all routes for the Enterprise B2B Product Catalog & Inventory Domain.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/catalog")
            // ── 3D CAD / STEP Conversion & Mesh Assets CRUD ─────────────────
            .service(
                web::scope("/3d-assets")
                    .route("", web::post().to(catalog_generate_3d_asset).wrap(RequirePermission::new("catalog:write")))
                    .route("", web::get().to(catalog_list_3d_assets).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::get().to(get_3d_asset).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::patch().to(update_3d_asset).wrap(RequirePermission::new("catalog:write")))
                    .route("/{id}", web::delete().to(delete_3d_asset).wrap(RequirePermission::new("catalog:admin")))
                    .route("/{id}/status", web::get().to(catalog_get_3d_asset_status).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}/cancel", web::post().to(cancel_3d_asset).wrap(RequirePermission::new("catalog:write")))
                    .route("/{id}/retry", web::post().to(retry_3d_asset).wrap(RequirePermission::new("catalog:write"))),
            )
            // Legacy singular aliases for backward compatibility
            .route("/3d-asset/generate", web::post().to(catalog_generate_3d_asset).wrap(RequirePermission::new("catalog:write")))
            .route("/3d-asset/list", web::get().to(catalog_list_3d_assets).wrap(RequirePermission::new("catalog:read")))
            .route("/3d-asset/{id}/status", web::get().to(catalog_get_3d_asset_status).wrap(RequirePermission::new("catalog:read")))
            .route("/3d-asset/{id}/cancel", web::post().to(cancel_3d_asset).wrap(RequirePermission::new("catalog:write")))
            .route("/3d-asset/{id}/retry", web::post().to(retry_3d_asset).wrap(RequirePermission::new("catalog:write")))

            // ── Neural Radiance Field (NeRF) Photogrammetry Renders ─────────
            .service(
                web::scope("/neural-renders")
                    .route("", web::post().to(create_neural_render).wrap(RequirePermission::new("catalog:write")))
                    .route("", web::get().to(list_neural_renders).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::get().to(get_neural_render).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::delete().to(delete_neural_render).wrap(RequirePermission::new("catalog:admin"))),
            )
            .route("/neural-render", web::post().to(create_neural_render).wrap(RequirePermission::new("catalog:write")))

            // ── Vision AI & NLP Automated Product Tagging ───────────────────
            .route("/auto-tag", web::post().to(auto_tag_product).wrap(RequirePermission::new("catalog:write")))
            .route("/auto-tag-image", web::post().to(auto_tag_image).wrap(RequirePermission::new("catalog:write")))

            // ── Dynamic Tagging & Categorization Rules CRUD ────────────────
            .service(
                web::scope("/tag-rules")
                    .route("", web::post().to(create_tag_rule).wrap(RequirePermission::new("catalog:write")))
                    .route("", web::get().to(list_tag_rules).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::get().to(get_tag_rule).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::patch().to(update_tag_rule).wrap(RequirePermission::new("catalog:write")))
                    .route("/{id}", web::delete().to(delete_tag_rule).wrap(RequirePermission::new("catalog:admin"))),
            )

            // ── Vector Semantic Product Search & Embeddings ─────────────────
            .route("/semantic-search", web::post().to(execute_semantic_search).wrap(RequirePermission::new("catalog:read")))
            .route("/search", web::post().to(execute_semantic_search).wrap(RequirePermission::new("catalog:read")))
            .service(
                web::scope("/search-configs")
                    .route("", web::post().to(create_search_config).wrap(RequirePermission::new("catalog:write")))
                    .route("", web::get().to(list_search_configs).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::get().to(get_search_config).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::patch().to(update_search_config).wrap(RequirePermission::new("catalog:write")))
                    .route("/{id}", web::delete().to(delete_search_config).wrap(RequirePermission::new("catalog:admin"))),
            )

            // ── Affinity-Based B2B Cross-Sell & Upsell Recommenders ────────
            .route("/cross-sells", web::post().to(list_cross_sells).wrap(RequirePermission::new("catalog:read")))
            .route("/cross-sells", web::get().to(list_cross_sells).wrap(RequirePermission::new("catalog:read")))
            .service(
                web::scope("/cross-sell-rules")
                    .route("", web::post().to(create_cross_sell_rule).wrap(RequirePermission::new("catalog:write")))
                    .route("", web::get().to(list_cross_sell_rules).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::get().to(get_cross_sell_rule).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::patch().to(update_cross_sell_rule).wrap(RequirePermission::new("catalog:write")))
                    .route("/{id}", web::delete().to(delete_cross_sell_rule).wrap(RequirePermission::new("catalog:admin"))),
            )

            // ── Personalized Customer-Specific Catalogs & Buyer Indices ────
            .route("/personalized-index/build", web::post().to(build_personalized_index).wrap(RequirePermission::new("catalog:write")))
            .service(
                web::scope("/personalized-indices")
                    .route("", web::post().to(create_personalized_index).wrap(RequirePermission::new("catalog:write")))
                    .route("", web::get().to(list_personalized_indices).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::get().to(get_personalized_index).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::patch().to(update_personalized_index).wrap(RequirePermission::new("catalog:write")))
                    .route("/{id}", web::delete().to(delete_personalized_index).wrap(RequirePermission::new("catalog:admin"))),
            )

            // ── Restored & Hardened Catalog Intelligence Engines ───────────
            .service(
                web::scope("/intelligence")
                    .route("/auto-tag-image", web::post().to(crate::handlers::catalog_intelligence::catalog_auto_tag_image).wrap(RequirePermission::new("catalog:write")))
                    .route("/semantic-search", web::post().to(crate::handlers::catalog_intelligence::catalog_semantic_search).wrap(RequirePermission::new("catalog:read")))
                    .route("/cross-sells", web::post().to(crate::handlers::catalog_intelligence::catalog_get_cross_sells).wrap(RequirePermission::new("catalog:read")))
                    .route("/personalized-index", web::post().to(crate::handlers::catalog_intelligence::catalog_build_personalized_index).wrap(RequirePermission::new("catalog:write"))),
            )

            // ── Autonomous Multi-Tenant Table Partitioning Engines ─────────
            .route("/partitioning/configure", web::post().to(configure_partitioning).wrap(RequirePermission::new("catalog:admin")))
            .service(
                web::scope("/partitioning")
                    .route("", web::post().to(create_partitioning_policy).wrap(RequirePermission::new("catalog:admin")))
                    .route("", web::get().to(list_partitioning_policies).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::get().to(get_partitioning_policy).wrap(RequirePermission::new("catalog:read")))
                    .route("/{id}", web::patch().to(update_partitioning_policy).wrap(RequirePermission::new("catalog:admin")))
                    .route("/{id}", web::delete().to(delete_partitioning_policy).wrap(RequirePermission::new("catalog:admin"))),
            ),
    );
}
