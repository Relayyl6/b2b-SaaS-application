import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "verifying", title: "Verifying Signatures", level: 2 },
  { id: "examples", title: "Code Examples", level: 2 },
]

export default function WebhookSignaturesDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Webhook Signatures</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Secure your webhook endpoints by verifying the HMAC-SHA256 signatures included in every payload.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Because webhook endpoints are typically publicly accessible on the internet, it is critical to verify that incoming requests actually originated from the CaaS Platform and were not spoofed by a third party.
          </p>
          <p className="leading-7 text-muted-foreground mb-4">
            To enable this, we sign every webhook payload using a secret that is generated when you register the webhook. 
            The signature is sent in the <code>X-Notification-Signature</code> HTTP header.
          </p>
        </section>

        <section id="verifying" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Verifying Signatures</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The signature is generated using HMAC with SHA-256. Follow these steps to verify the signature in your application:
          </p>
          <ol className="list-decimal pl-6 space-y-2 text-muted-foreground mb-4">
            <li>Extract the <code>X-Notification-Signature</code> header from the request.</li>
            <li>Note that the signature is prefixed with <code>sha256=</code>. You may need to strip this prefix before comparing, or include it in your calculated signature.</li>
            <li>Compute an HMAC with the SHA256 hash function, using your webhook secret as the key, and the <strong>raw HTTP request body</strong> as the message.</li>
            <li>Compare your computed signature to the one provided in the header. Use a constant-time string comparison to prevent timing attacks.</li>
          </ol>
          <div className="bg-destructive/10 text-destructive border-l-4 border-destructive p-4 my-4 text-sm">
            <strong>Important:</strong> You must use the raw, unmodified request body for the HMAC computation. If your web framework parses the JSON and you try to re-stringify it, the formatting (like spaces and newlines) may change, resulting in a signature mismatch.
          </div>
        </section>

        <section id="examples" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Code Examples</h2>
          
          <h3 className="text-lg font-semibold mt-6 mb-4">Node.js (Express)</h3>
          <p className="leading-7 text-muted-foreground mb-4">
            In Express, you must capture the raw body before it is parsed by <code>express.json()</code>.
          </p>
          <DocsCodeBlock 
            language="javascript"
            code={`const express = require('express');
const crypto = require('crypto');

const app = express();
const WEBHOOK_SECRET = '<YOUR_WEBHOOK_SECRET>';

// Middleware to capture raw body
app.use(express.json({
  verify: (req, res, buf) => {
    req.rawBody = buf;
  }
}));

app.post('/webhooks/caas', (req, res) => {
  const signature = req.headers['x-notification-signature'];
  
  if (!signature) {
    return res.status(400).send('Missing signature');
  }

  // Compute the expected signature
  const expectedSignature = 'sha256=' + crypto
    .createHmac('sha256', WEBHOOK_SECRET)
    .update(req.rawBody)
    .digest('hex');
    
  // Use constant-time comparison
  if (!crypto.timingSafeEqual(Buffer.from(signature), Buffer.from(expectedSignature))) {
    return res.status(401).send('Invalid signature');
  }

  // Signature is valid, process event
  const event = req.body;
  const eventType = req.headers['x-event-type'];
  
  console.log(\`Received valid event: \${eventType}\`);
  
  res.status(200).send('OK');
});`}
          />

          <h3 className="text-lg font-semibold mt-8 mb-4">Rust (Actix-Web)</h3>
          <DocsCodeBlock 
            language="rust"
            code={`use actix_web::{web, HttpRequest, HttpResponse};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

pub async fn webhook_handler(
    req: HttpRequest,
    body: web::Bytes,
) -> HttpResponse {
    let secret = "<YOUR_WEBHOOK_SECRET>";
    
    let signature_header = match req.headers().get("x-notification-signature") {
        Some(val) => val.to_str().unwrap_or(""),
        None => return HttpResponse::BadRequest().body("Missing signature"),
    };
    
    // Compute our signature
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC can take key of any size");
    mac.update(&body);
    let result = mac.finalize().into_bytes();
    let expected = format!("sha256={}", hex::encode(result));
    
    // Constant time comparison
    if signature_header.as_bytes().ct_eq(expected.as_bytes()).unwrap_u8() == 1 {
        HttpResponse::Ok().finish()
    } else {
        HttpResponse::Unauthorized().body("Invalid signature")
    }
}`}
          />
        </section>
      </div>

      <div className="hidden xl:block w-64 shrink-0">
        <div className="sticky top-12 pt-4">
          <TableOfContents items={tocItems} />
        </div>
      </div>
    </div>
  )
}
