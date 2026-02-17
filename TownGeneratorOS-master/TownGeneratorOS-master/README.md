# Medieval Fantasy City Generator
This is the source code of the [Medieval Fantasy City Generator](https://watabou.itch.io/medieval-fantasy-city-generator/) (also available [here](http://fantasycities.watabou.ru/?size=15&seed=682063530)). It 
lacks some of the latest features, namely waterbodies, options UI and some smaller ones. Maybe I'll update it later. 

You'll need [OpenFL](https://github.com/openfl/openfl) and [msignal](https://github.com/massiveinteractive/msignal) 
to run this code, both available through `haxelib`.

# Full Rust ECS RPG/MMO Architecture Example

Below is a comprehensive Rust ECS (Bevy) template for an RPG/MMO, mapping Unreal Engine Blueprint node categories to idiomatic Rust code. This covers core gameplay systems, data structures, and event-driven logic, and is ready for expansion.

```rust
// Cargo.toml dependencies:
// bevy = "0.13"
// serde = { version = "1.0", features = ["derive"] }

use bevy::prelude::*;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

// --- Components ---

#[derive(Component)]
struct Player;

#[derive(Component, Serialize, Deserialize)]
struct Health {
    current: i32,
    max: i32,
}

#[derive(Component, Serialize, Deserialize)]
struct Inventory {
    items: Vec<Item>,
}

#[derive(Component, Serialize, Deserialize, Clone)]
struct Item {
    id: u32,
    name: String,
    // Add more item fields as needed
}

#[derive(Component, Serialize, Deserialize, Clone)]
struct Quest {
    id: u32,
    state: QuestState,
    progress: u32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
enum QuestState {
    Inactive,
    Active,
    Completed,
}

#[derive(Component)]
struct AI {
    state: AIState,
}

#[derive(Clone)]
enum AIState {
    Idle,
    Patrol,
    Chase(Entity),
    Attack(Entity),
}

#[derive(Component)]
struct Networked {
    id: u64,
}

#[derive(Component)]
struct AnimationState {
    current: String,
    timer: Timer,
}

#[derive(Component)]
struct Cooldown(Timer);

#[derive(Component)]
struct PhysicsBody; // Placeholder for physics integration

#[derive(Component)]
struct PlayerInput {
    direction: Vec3,
    speed: f32,
}

// --- Events ---

struct DamageEvent {
    entity: Entity,
    amount: i32,
}

struct ItemPickupEvent {
    player: Entity,
    item: Item,
}

struct QuestUpdateEvent {
    quest_id: u32,
    progress: u32,
}

// --- Systems ---

fn movement_system(
    mut query: Query<(&mut Transform, &PlayerInput)>,
    time: Res<Time>,
) {
    for (mut transform, input) in query.iter_mut() {
        transform.translation += input.direction * input.speed * time.delta_seconds();
    }
}

fn combat_system(
    mut events: EventReader<DamageEvent>,
    mut query: Query<&mut Health>,
) {
    for event in events.iter() {
        if let Ok(mut health) = query.get_mut(event.entity) {
            health.current -= event.amount;
            if health.current <= 0 {
                // Handle death (despawn, respawn, etc.)
            }
        }
    }
}

fn inventory_system(
    mut events: EventReader<ItemPickupEvent>,
    mut query: Query<&mut Inventory>,
) {
    for event in events.iter() {
        if let Ok(mut inventory) = query.get_mut(event.player) {
            inventory.items.push(event.item.clone());
        }
    }
}

fn quest_system(
    mut events: EventReader<QuestUpdateEvent>,
    mut query: Query<&mut Quest>,
) {
    for event in events.iter() {
        for mut quest in query.iter_mut() {
            if quest.id == event.quest_id && quest.state == QuestState::Active {
                quest.progress = event.progress;
                if quest.progress >= 100 {
                    quest.state = QuestState::Completed;
                }
            }
        }
    }
}

fn ai_system(
    mut query: Query<(&mut AI, &mut Transform)>,
    time: Res<Time>,
) {
    for (mut ai, mut transform) in query.iter_mut() {
        match &ai.state {
            AIState::Idle => { /* Do nothing */ }
            AIState::Patrol => {
                // Example: move in a circle
                let t = time.elapsed_seconds();
                transform.translation.x = t.cos() * 5.0;
                transform.translation.y = t.sin() * 5.0;
            }
            AIState::Chase(_target) => {
                // Move towards target (not implemented)
            }
            AIState::Attack(_target) => {
                // Attack logic (not implemented)
            }
        }
    }
}

fn animation_system(
    mut query: Query<&mut AnimationState>,
    time: Res<Time>,
) {
    for mut anim in query.iter_mut() {
        anim.timer.tick(time.delta());
        if anim.timer.finished() {
            // Advance animation frame or state
        }
    }
}

fn cooldown_system(
    mut query: Query<&mut Cooldown>,
    time: Res<Time>,
) {
    for mut cooldown in query.iter_mut() {
        cooldown.0.tick(time.delta());
        // Ready when finished
    }
}

fn physics_system(
    mut query: Query<(&mut Transform, &PhysicsBody)>,
    // Add physics resources as needed
) {
    for (_transform, _body) in query.iter_mut() {
        // Integrate physics, handle collisions
    }
}

fn networking_system(
    mut query: Query<&mut Networked>,
    // Add networking resources as needed
) {
    for _net in query.iter_mut() {
        // Sync state, handle RPCs, authority checks
    }
}

fn audio_system(
    // Add audio resources and event readers as needed
) {
    // Play sounds on events
}

fn ui_system(
    // Add UI resources and queries as needed
) {
    // Update UI from game state
}

fn save_load_system(
    // Add resources for saving/loading
) {
    // Serialize/deserialize game state with serde
}

// --- Data-driven configs ---

#[derive(Deserialize)]
struct ItemConfig {
    id: u32,
    name: String,
    // ...
}

#[derive(Deserialize)]
struct QuestConfig {
    id: u32,
    description: String,
    // ...
}

// --- Main App ---

fn setup(mut commands: Commands) {
    commands.spawn((
        Player,
        Health { current: 100, max: 100 },
        Inventory { items: vec![] },
        Quest { id: 1, state: QuestState::Active, progress: 0 },
        Transform::default(),
        GlobalTransform::default(),
        PlayerInput { direction: Vec3::ZERO, speed: 5.0 },
    ));
    commands.spawn((
        AI { state: AIState::Patrol },
        Health { current: 50, max: 50 },
        Transform::default(),
        GlobalTransform::default(),
    ));
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_event::<DamageEvent>()
        .add_event::<ItemPickupEvent>()
        .add_event::<QuestUpdateEvent>()
        .add_startup_system(setup)
        .add_system(movement_system)
        .add_system(combat_system)
        .add_system(inventory_system)
        .add_system(quest_system)
        .add_system(ai_system)
        .add_system(animation_system)
        .add_system(cooldown_system)
        .add_system(physics_system)
        .add_system(networking_system)
        .add_system(audio_system)
        .add_system(ui_system)
        .add_system(save_load_system)
        .run();
}
