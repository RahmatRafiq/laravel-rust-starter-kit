mod handle_inertia_requests;
mod security_audit;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use security_audit::{capture_security_context, detect_attacks, record_denied_requests};

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
