use serde::{Deserialize, Serialize};
use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct Entity {
    id: u64,
    generation: u32,
}

impl Entity {
    pub fn id(self) -> u64 {
        self.id
    }

    pub fn generation(self) -> u32 {
        self.generation
    }
}

#[derive(Default)]
pub struct World {
    next_entity_id: u64,
    entities: Vec<Entity>,
    resources: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl World {
    pub fn spawn(&mut self) -> Entity {
        let entity = Entity {
            id: self.next_entity_id,
            generation: 0,
        };
        self.next_entity_id += 1;
        self.entities.push(entity);
        entity
    }

    pub fn despawn(&mut self, entity: Entity) -> bool {
        let Some(index) = self
            .entities
            .iter()
            .position(|candidate| *candidate == entity)
        else {
            return false;
        };

        self.entities.swap_remove(index);
        true
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.entities.contains(&entity)
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    pub fn entities(&self) -> impl Iterator<Item = Entity> + '_ {
        self.entities.iter().copied()
    }

    pub fn insert_resource<T>(&mut self, resource: T)
    where
        T: Any + Send + Sync,
    {
        self.resources.insert(TypeId::of::<T>(), Box::new(resource));
    }

    pub fn get_resource<T>(&self) -> Option<&T>
    where
        T: Any + Send + Sync,
    {
        self.resources
            .get(&TypeId::of::<T>())
            .and_then(|resource| resource.downcast_ref())
    }

    pub fn get_resource_mut<T>(&mut self) -> Option<&mut T>
    where
        T: Any + Send + Sync,
    {
        self.resources
            .get_mut(&TypeId::of::<T>())
            .and_then(|resource| resource.downcast_mut())
    }

    pub fn remove_resource<T>(&mut self) -> Option<T>
    where
        T: Any + Send + Sync,
    {
        self.resources
            .remove(&TypeId::of::<T>())
            .and_then(|resource| resource.downcast::<T>().ok())
            .map(|resource| *resource)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawns_and_despawns_entities() {
        let mut world = World::default();
        let entity = world.spawn();

        assert!(world.contains(entity));
        assert_eq!(world.entity_count(), 1);
        assert!(world.despawn(entity));
        assert!(!world.contains(entity));
    }

    #[test]
    fn stores_typed_resources() {
        let mut world = World::default();
        world.insert_resource::<u32>(7);

        *world.get_resource_mut::<u32>().unwrap() += 1;

        assert_eq!(world.get_resource::<u32>(), Some(&8));
    }
}
