//! Native Ability registration; the application lives in `filmcraft`.
#![cfg(target_env = "ohos")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

#[openharmony_ability_derive::ability]
fn openharmony(app: openharmony_ability::OpenHarmonyApp) {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| filmcraft::start(app))) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => log::error!("FilmCraft startup failed: {error}"),
        Err(_) => log::error!("FilmCraft's OpenHarmony host stopped unexpectedly; see Logs for the crash report"),
    }
}
