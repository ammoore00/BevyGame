use crate::characters::attack::AttackHit;
use crate::prelude::Player;
use audio::events::AudioSettingsExt;
use audio::prelude::*;
use bevy::prelude::*;
use common::{PauseRequester, ReleasePause, RequestPause};
use std::time::Duration;
use bevy::audio::Volume;
use render::ScreenShake;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, update_hit_stop);

    app.add_observer(on_player_hit);
}

const PLAYER_DAMAGE_HIT_STOP_DURATION: Duration = Duration::from_millis(100);

#[derive(Resource)]
struct PlayerDamageHitStopTracker(Timer);

struct PlayerDamageHitStop;
impl PauseRequester for PlayerDamageHitStop {
    fn debug_name() -> &'static str {
        "player_damage_hitstop"
    }
}

fn on_player_hit(
    event: On<AttackHit>,
    player: Single<Entity, With<Player>>,
    mut commands: Commands,
) {
    if player.entity() != event.entity {
        return;
    }

    commands.trigger(
        PlayAudio::new(
            player.entity(),
            "sfx/sword_impact_hit_1".parse().unwrap(),
            AudioChannel::SoundEffects,
        )
        .with_playback_settings(PlaybackSettings {
            volume: Volume::Linear(0.5),
            ..default()
        })
        .with_extra_settings(AudioSettingsExt {
            pause_setting_override: Some(false),
        }),
    );

    commands.trigger(ScreenShake::default());

    commands.trigger(RequestPause::new_simulation::<PlayerDamageHitStop>());
    commands.insert_resource(PlayerDamageHitStopTracker(Timer::new(
        PLAYER_DAMAGE_HIT_STOP_DURATION,
        TimerMode::Once,
    )));
}

fn update_hit_stop(
    tracker: If<ResMut<PlayerDamageHitStopTracker>>,
    time: Res<Time>,
    mut commands: Commands,
) {
    let timer = &mut tracker.into_inner().0;
    timer.tick(time.delta());

    if timer.just_finished() {
        commands.remove_resource::<PlayerDamageHitStopTracker>();
        commands.trigger(ReleasePause::new::<PlayerDamageHitStop>());
    }
}
