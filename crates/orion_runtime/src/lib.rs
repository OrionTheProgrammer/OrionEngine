use orion_core::{Scheduler, Time};
use orion_world::World;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum RuntimeState {
    Booting,
    Running,
    Paused,
    ShuttingDown,
    Stopped,
}

pub trait Scene: Send {
    fn name(&self) -> &str;

    fn on_enter(&mut self, _world: &mut World) {}

    fn update(&mut self, _world: &mut World, _time: &Time) {}

    fn fixed_update(&mut self, _world: &mut World, _time: &Time) {}

    fn on_exit(&mut self, _world: &mut World) {}
}

#[derive(Default)]
pub struct SceneStack {
    scenes: Vec<Box<dyn Scene>>,
}

impl SceneStack {
    pub fn push(&mut self, mut scene: Box<dyn Scene>, world: &mut World) {
        scene.on_enter(world);
        self.scenes.push(scene);
    }

    pub fn pop(&mut self, world: &mut World) -> Option<Box<dyn Scene>> {
        let mut scene = self.scenes.pop()?;
        scene.on_exit(world);
        Some(scene)
    }

    pub fn current_name(&self) -> Option<&str> {
        self.scenes.last().map(|scene| scene.name())
    }

    pub fn len(&self) -> usize {
        self.scenes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.scenes.is_empty()
    }

    fn update_current(&mut self, world: &mut World, time: &Time) {
        if let Some(scene) = self.scenes.last_mut() {
            scene.update(world, time);
        }
    }

    fn fixed_update_current(&mut self, world: &mut World, time: &Time) {
        if let Some(scene) = self.scenes.last_mut() {
            scene.fixed_update(world, time);
        }
    }
}

pub struct Runtime {
    state: RuntimeState,
    world: World,
    scenes: SceneStack,
    scheduler: Scheduler<World>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            state: RuntimeState::Booting,
            world: World::default(),
            scenes: SceneStack::default(),
            scheduler: Scheduler::default(),
        }
    }
}

impl Runtime {
    pub fn state(&self) -> RuntimeState {
        self.state
    }

    pub fn start(&mut self) {
        self.state = RuntimeState::Running;
    }

    pub fn pause(&mut self) {
        if self.state == RuntimeState::Running {
            self.state = RuntimeState::Paused;
        }
    }

    pub fn resume(&mut self) {
        if self.state == RuntimeState::Paused {
            self.state = RuntimeState::Running;
        }
    }

    pub fn shutdown(&mut self) {
        self.state = RuntimeState::ShuttingDown;
    }

    pub fn stop(&mut self) {
        self.state = RuntimeState::Stopped;
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    pub fn scenes(&self) -> &SceneStack {
        &self.scenes
    }

    pub fn push_scene(&mut self, scene: Box<dyn Scene>) {
        self.scenes.push(scene, &mut self.world);
    }

    pub fn pop_scene(&mut self) -> Option<Box<dyn Scene>> {
        self.scenes.pop(&mut self.world)
    }

    pub fn scheduler_mut(&mut self) -> &mut Scheduler<World> {
        &mut self.scheduler
    }

    pub fn update(&mut self, time: &Time) {
        if self.state != RuntimeState::Running {
            return;
        }

        self.scenes.update_current(&mut self.world, time);
        self.scheduler.run_update(&mut self.world);
    }

    pub fn fixed_update(&mut self, time: &Time) {
        if self.state != RuntimeState::Running {
            return;
        }

        self.scenes.fixed_update_current(&mut self.world, time);
        self.scheduler.run_fixed_update(&mut self.world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    struct CounterScene;

    impl Scene for CounterScene {
        fn name(&self) -> &str {
            "Counter"
        }

        fn update(&mut self, world: &mut World, _time: &Time) {
            *world.get_resource_mut::<u32>().unwrap() += 1;
        }
    }

    #[test]
    fn updates_only_while_running() {
        let mut runtime = Runtime::default();
        runtime.world_mut().insert_resource::<u32>(0);
        runtime.push_scene(Box::new(CounterScene));
        let time = Time::new(Duration::from_millis(16));

        runtime.update(&time);
        assert_eq!(runtime.world().get_resource::<u32>(), Some(&0));

        runtime.start();
        runtime.update(&time);
        assert_eq!(runtime.world().get_resource::<u32>(), Some(&1));
    }
}
