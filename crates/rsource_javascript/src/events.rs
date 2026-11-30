use anyhow::Context;
use deno_core::JsRuntime;

pub(crate) enum GameEvent {
    Start,
    Update(f32),
}

pub(crate) fn dispatch(runtime: &mut JsRuntime, event: GameEvent) -> anyhow::Result<()> {
    let script = match event {
        GameEvent::Start => "globalThis.onStart?.();".to_owned(),
        GameEvent::Update(delta_seconds) => {
            format!("globalThis.onUpdate?.({delta_seconds});")
        }
    };

    let event_result = runtime
        .execute_script("rsource:event", script)
        .map_err(anyhow::Error::from)
        .context("JavaScript game event failed");
    let poll_result = runtime
        .execute_script(
            "rsource:command_poll",
            "globalThis.__rsourceCommandPoll();",
        )
        .map_err(anyhow::Error::from)
        .context("JavaScript command result polling failed");
    event_result?;
    poll_result?;
    Ok(())
}
