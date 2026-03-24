use anyhow::Result;
use rudology_core::{SimulationApp, TickClock};
use rudology_gameplay::{
    BattleSummary, MassiveBattleConfig, battle_summary, install as install_gameplay,
    spawn_massive_battle,
};
use rudology_host_wgpu::{HostedApp, run_native};
use rudology_render::{SceneSnapshot, snapshot_from_world};

const FIXED_STEP_SECONDS: f32 = 1.0 / 30.0;
const MAX_STEPS_PER_FRAME: u32 = 4;

fn main() -> Result<()> {
    run_native(RtsSandboxApp::new())
}

struct RtsSandboxApp {
    simulation: SimulationApp,
    accumulator_seconds: f32,
    last_summary: BattleSummary,
}

impl RtsSandboxApp {
    fn new() -> Self {
        let mut simulation = SimulationApp::new();
        simulation.configure(install_gameplay);
        spawn_massive_battle(&mut simulation, MassiveBattleConfig::ten_thousand_units());

        let last_summary = battle_summary(simulation.world());

        Self {
            simulation,
            accumulator_seconds: 0.0,
            last_summary,
        }
    }
}

impl HostedApp for RtsSandboxApp {
    fn title(&self) -> String {
        let tick = self.simulation.world().resource::<TickClock>().tick;
        format!(
            "Rudology Sandbox | 10k RTS Minimal GAS | Tick {} | Alive {} | Blue {} | Red {} | Kills B/R {}/{}",
            tick,
            self.last_summary.alive_total,
            self.last_summary.alive_by_team[0],
            self.last_summary.alive_by_team[1],
            self.last_summary.kills_by_team[0],
            self.last_summary.kills_by_team[1]
        )
    }

    fn on_frame(&mut self, frame_delta_seconds: f32) {
        self.accumulator_seconds += frame_delta_seconds;

        let mut steps = 0;
        while self.accumulator_seconds >= FIXED_STEP_SECONDS && steps < MAX_STEPS_PER_FRAME {
            self.simulation.tick(FIXED_STEP_SECONDS);
            self.accumulator_seconds -= FIXED_STEP_SECONDS;
            steps += 1;
        }

        self.last_summary = battle_summary(self.simulation.world());
    }

    fn snapshot(&mut self) -> SceneSnapshot {
        snapshot_from_world(self.simulation.world_mut())
    }
}
