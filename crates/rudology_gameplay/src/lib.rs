use bevy_ecs::prelude::*;
use rudology_core::{ActorSpec, Position, SimulationApp, TeamId, TickClock, Velocity};

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health {
    pub current: i32,
    pub max: i32,
}

impl Health {
    pub const fn new(max: i32) -> Self {
        Self { current: max, max }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Attributes {
    pub move_speed: f32,
    pub attack_damage: i32,
    pub attack_range: f32,
    pub attack_period: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct AutoAttack {
    pub cooldown_remaining: f32,
}

impl Default for AutoAttack {
    fn default() -> Self {
        Self {
            cooldown_remaining: 0.0,
        }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CombatTarget(pub Entity);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DamageEffect {
    pub source: Entity,
    pub target: Entity,
    pub amount: i32,
}

#[derive(Resource, Debug, Default)]
pub struct EffectQueue(pub Vec<DamageEffect>);

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BattleSummary {
    pub total_spawned: u32,
    pub alive_total: u32,
    pub alive_by_team: [u32; 2],
    pub kills_by_team: [u32; 2],
}

impl Default for BattleSummary {
    fn default() -> Self {
        Self {
            total_spawned: 0,
            alive_total: 0,
            alive_by_team: [0, 0],
            kills_by_team: [0, 0],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MassiveBattleConfig {
    pub lanes: u16,
    pub ranks_per_lane: u16,
    pub world_size: [f32; 2],
    pub lane_spacing: f32,
    pub rank_spacing: f32,
    pub unit_size: [f32; 2],
}

impl MassiveBattleConfig {
    pub const fn ten_thousand_units() -> Self {
        Self {
            lanes: 100,
            ranks_per_lane: 50,
            world_size: [2400.0, 1400.0],
            lane_spacing: 12.0,
            rank_spacing: 8.0,
            unit_size: [6.0, 6.0],
        }
    }

    pub fn total_units(self) -> u32 {
        self.lanes as u32 * self.ranks_per_lane as u32 * 2
    }
}

pub fn install(world: &mut World, schedule: &mut Schedule) {
    if !world.contains_resource::<EffectQueue>() {
        world.insert_resource(EffectQueue::default());
    }
    if !world.contains_resource::<BattleSummary>() {
        world.insert_resource(BattleSummary::default());
    }

    schedule.add_systems((
        steer_towards_target_system,
        auto_attack_system,
        apply_damage_system,
        cleanup_dead_system,
        refresh_battle_summary_system,
    ));
}

pub fn spawn_massive_battle(app: &mut SimulationApp, config: MassiveBattleConfig) {
    app.set_world_space(config.world_size[0], config.world_size[1]);

    let total_per_team = config.lanes as usize * config.ranks_per_lane as usize;
    let mut team_blue = Vec::with_capacity(total_per_team);
    let mut team_red = Vec::with_capacity(total_per_team);

    let lane_origin_y =
        (config.world_size[1] - config.lanes as f32 * config.lane_spacing) * 0.5 + 24.0;
    let blue_anchor_x = config.world_size[0] * 0.28;
    let red_anchor_x = config.world_size[0] * 0.72;

    for lane in 0..config.lanes {
        let y = lane_origin_y + lane as f32 * config.lane_spacing;

        for rank in 0..config.ranks_per_lane {
            let offset = rank as f32 * config.rank_spacing;
            let blue_is_ranged = rank % 8 == 0;
            let red_is_ranged = rank % 8 == 0;

            let blue = app.spawn_actor(ActorSpec {
                name: "blue-unit",
                position: [blue_anchor_x - offset, y],
                velocity: [0.0, 0.0],
                size: config.unit_size,
                color: if blue_is_ranged {
                    [0.54, 0.78, 1.0, 1.0]
                } else {
                    [0.23, 0.54, 0.94, 1.0]
                },
                team: 0,
                lane,
                formation_index: rank,
            });
            app.world_mut().entity_mut(blue).insert((
                Health::new(if blue_is_ranged { 65 } else { 90 }),
                Attributes {
                    move_speed: if blue_is_ranged { 34.0 } else { 28.0 },
                    attack_damage: if blue_is_ranged { 5 } else { 8 },
                    attack_range: if blue_is_ranged { 46.0 } else { 10.0 },
                    attack_period: if blue_is_ranged { 0.95 } else { 0.65 },
                },
                AutoAttack::default(),
            ));
            team_blue.push(blue);

            let red = app.spawn_actor(ActorSpec {
                name: "red-unit",
                position: [red_anchor_x + offset, y],
                velocity: [0.0, 0.0],
                size: config.unit_size,
                color: if red_is_ranged {
                    [1.0, 0.74, 0.67, 1.0]
                } else {
                    [0.90, 0.31, 0.27, 1.0]
                },
                team: 1,
                lane,
                formation_index: rank,
            });
            app.world_mut().entity_mut(red).insert((
                Health::new(if red_is_ranged { 65 } else { 90 }),
                Attributes {
                    move_speed: if red_is_ranged { 34.0 } else { 28.0 },
                    attack_damage: if red_is_ranged { 5 } else { 8 },
                    attack_range: if red_is_ranged { 46.0 } else { 10.0 },
                    attack_period: if red_is_ranged { 0.95 } else { 0.65 },
                },
                AutoAttack::default(),
            ));
            team_red.push(red);
        }
    }

    for index in 0..team_blue.len() {
        let blue = team_blue[index];
        let red = team_red[index];
        app.world_mut().entity_mut(blue).insert(CombatTarget(red));
        app.world_mut().entity_mut(red).insert(CombatTarget(blue));
    }

    app.world_mut().insert_resource(BattleSummary {
        total_spawned: config.total_units(),
        alive_total: config.total_units(),
        alive_by_team: [config.total_units() / 2, config.total_units() / 2],
        kills_by_team: [0, 0],
    });
}

pub fn battle_summary(world: &World) -> BattleSummary {
    *world.resource::<BattleSummary>()
}

fn steer_towards_target_system(
    mut movers: Query<(&Position, &mut Velocity, &Attributes, &CombatTarget)>,
    positions: Query<&Position>,
) {
    for (position, mut velocity, attributes, target) in &mut movers {
        let Ok(target_position) = positions.get(target.0) else {
            velocity.x = 0.0;
            velocity.y = 0.0;
            continue;
        };

        let dx = target_position.x - position.x;
        let dy = target_position.y - position.y;
        let distance_sq = dx * dx + dy * dy;

        if distance_sq <= attributes.attack_range * attributes.attack_range {
            velocity.x = 0.0;
            velocity.y = 0.0;
            continue;
        }

        let distance = distance_sq.sqrt().max(0.001);
        velocity.x = dx / distance * attributes.move_speed;
        velocity.y = dy / distance * attributes.move_speed;
    }
}

fn auto_attack_system(
    clock: Res<TickClock>,
    mut queue: ResMut<EffectQueue>,
    mut attackers: Query<(
        Entity,
        &Position,
        &Attributes,
        &CombatTarget,
        &mut AutoAttack,
    )>,
    target_positions: Query<&Position>,
) {
    for (entity, position, attributes, target, mut state) in &mut attackers {
        state.cooldown_remaining = (state.cooldown_remaining - clock.delta_seconds).max(0.0);
        if state.cooldown_remaining > 0.0 {
            continue;
        }

        let Ok(target_position) = target_positions.get(target.0) else {
            continue;
        };

        let dx = target_position.x - position.x;
        let dy = target_position.y - position.y;
        let distance_sq = dx * dx + dy * dy;
        if distance_sq > attributes.attack_range * attributes.attack_range {
            continue;
        }

        queue.0.push(DamageEffect {
            source: entity,
            target: target.0,
            amount: attributes.attack_damage,
        });
        state.cooldown_remaining = attributes.attack_period;
    }
}

fn apply_damage_system(mut queue: ResMut<EffectQueue>, mut query: Query<&mut Health>) {
    let pending = std::mem::take(&mut queue.0);
    for effect in pending {
        if let Ok(mut health) = query.get_mut(effect.target) {
            health.current = (health.current - effect.amount).max(0);
        }
    }
}

fn cleanup_dead_system(
    mut commands: Commands,
    dead_query: Query<(Entity, &TeamId, &Health), With<CombatTarget>>,
    mut summary: ResMut<BattleSummary>,
) {
    for (entity, team, health) in &dead_query {
        if health.current > 0 {
            continue;
        }

        let killer_team = if team.0 == 0 { 1 } else { 0 };
        if (killer_team as usize) < summary.kills_by_team.len() {
            summary.kills_by_team[killer_team as usize] += 1;
        }
        commands.entity(entity).despawn();
    }
}

fn refresh_battle_summary_system(query: Query<&TeamId>, mut summary: ResMut<BattleSummary>) {
    let mut alive_by_team = [0u32; 2];
    let mut total = 0u32;
    for team in &query {
        total += 1;
        if let Some(slot) = alive_by_team.get_mut(team.0 as usize) {
            *slot += 1;
        }
    }

    summary.alive_total = total;
    summary.alive_by_team = alive_by_team;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_damage_reduces_health() {
        let mut world = World::new();
        let mut schedule = Schedule::default();
        world.insert_resource(TickClock {
            tick: 1,
            delta_seconds: 0.25,
        });

        install(&mut world, &mut schedule);

        let target = world.spawn(Health::new(10)).id();
        world.resource_mut::<EffectQueue>().0.push(DamageEffect {
            source: target,
            target,
            amount: 3,
        });

        schedule.run(&mut world);
        assert_eq!(world.get::<Health>(target).unwrap().current, 7);
    }

    #[test]
    fn massive_battle_spawns_requested_unit_count() {
        let mut app = SimulationApp::new();
        app.configure(install);
        spawn_massive_battle(
            &mut app,
            MassiveBattleConfig {
                lanes: 10,
                ranks_per_lane: 5,
                world_size: [800.0, 600.0],
                lane_spacing: 16.0,
                rank_spacing: 10.0,
                unit_size: [5.0, 5.0],
            },
        );

        let summary = battle_summary(app.world());
        assert_eq!(summary.total_spawned, 100);
        assert_eq!(summary.alive_total, 100);
    }
}
