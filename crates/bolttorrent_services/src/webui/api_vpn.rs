//! `app/vpn…`: what the window's VPN page does, for the built-in page and scripts. The words of a refusal are the
//! service's own.

use serde_json::{Value, json};

use super::{
    api::{ApiResult, Ctx, bad, not_found},
    http::Reply,
};
use crate::{VpnScope, VpnView, VpnWay};

/// More than any WireGuard file has.
const MAX_FILE: usize = 256 * 1024;

pub async fn call(ctx: &mut Ctx<'_>, name: &str) -> ApiResult {
    let state = ctx.state.clone();
    let (vpns, engine) = (&state.vpns, &state.engine);
    let missing = |what: &str| bad(format!("\"{what}\" is missing"));
    match name {
        "vpn" => {
            // Who is there and what others see is asked aside: this answers at once with what is known.
            let look = state.clone();
            if !engine.is_offline() {
                state.rt.spawn(async move { look.vpns.look_once(&look.engine).await });
            }
            return Ok(Reply::json(&said(&vpns.view(engine))));
        }
        "vpnUse" => {
            let way = ctx.p.text("way").ok_or_else(|| missing("way"))?.to_owned();
            // What shares the way with the downloads now goes on sharing it; Air's own adapter stays.
            let both = vpns.view(engine).ways.iter().any(|w| w.downloads && w.air);
            let scope = if both { VpnScope::All } else { VpnScope::Downloads };
            vpns.take(engine, &way, scope).await?;
        }
        "vpnOff" => vpns.leave(engine).await?,
        "vpnUndo" => vpns.undo(engine).await?,
        "vpnRemove" => vpns.remove(engine, ctx.p.text("way").ok_or_else(|| missing("way"))?)?,
        "vpnAdd" => {
            let way = match (ctx.p.text("proxy"), ctx.p.text("file")) {
                (Some(proxy), _) => vpns.add_proxy(proxy).await?,
                (None, Some(text)) if text.len() > MAX_FILE => return Err(bad("This is not a WireGuard file: it is too big")),
                (None, Some(text)) => vpns.add_text(ctx.p.text("name").unwrap_or("WireGuard"), text)?,
                (None, None) => return Err(missing("file")),
            };
            return Ok(Reply::json(&json!({ "way": way })));
        }
        _ => return Err(not_found("Endpoint does not exist")),
    }
    Ok(Reply::ok())
}

/// The list as the page reads it. No key and no password is in it: the service never shows them.
fn said(view: &VpnView) -> Value {
    let way = |w: &VpnWay| {
        let mut one = json!(w);
        // `{"lost": why}` and `"on"` alike: a word, and the reason apart.
        if let Some(why) = one["state"].get("lost").cloned() {
            (one["state"], one["why"]) = ("lost".into(), why);
        }
        one
    };
    let mut out = json!(view);
    out["ways"] = view.ways.iter().map(way).collect();
    out
}
