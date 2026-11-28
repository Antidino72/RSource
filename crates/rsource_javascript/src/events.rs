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

    runtime.execute_script("rsource:event", script)?;
    Ok(())
}
