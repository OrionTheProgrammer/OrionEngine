#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SystemLabel(String);

impl SystemLabel {
    pub fn new(label: impl Into<String>) -> Self {
        Self(label.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

struct System<C> {
    label: SystemLabel,
    run: Box<dyn FnMut(&mut C) + Send + 'static>,
}

pub struct Scheduler<C> {
    update_systems: Vec<System<C>>,
    fixed_update_systems: Vec<System<C>>,
}

impl<C> Default for Scheduler<C> {
    fn default() -> Self {
        Self {
            update_systems: Vec::new(),
            fixed_update_systems: Vec::new(),
        }
    }
}

impl<C> Scheduler<C> {
    pub fn add_update_system(
        &mut self,
        label: impl Into<String>,
        system: impl FnMut(&mut C) + Send + 'static,
    ) {
        self.update_systems.push(System {
            label: SystemLabel::new(label),
            run: Box::new(system),
        });
    }

    pub fn add_fixed_update_system(
        &mut self,
        label: impl Into<String>,
        system: impl FnMut(&mut C) + Send + 'static,
    ) {
        self.fixed_update_systems.push(System {
            label: SystemLabel::new(label),
            run: Box::new(system),
        });
    }

    pub fn update_labels(&self) -> impl Iterator<Item = &SystemLabel> {
        self.update_systems.iter().map(|system| &system.label)
    }

    pub fn fixed_update_labels(&self) -> impl Iterator<Item = &SystemLabel> {
        self.fixed_update_systems.iter().map(|system| &system.label)
    }

    pub fn run_update(&mut self, context: &mut C) {
        for system in &mut self.update_systems {
            (system.run)(context);
        }
    }

    pub fn run_fixed_update(&mut self, context: &mut C) {
        for system in &mut self.fixed_update_systems {
            (system.run)(context);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_systems_in_registration_order() {
        let mut scheduler = Scheduler::<Vec<&'static str>>::default();
        scheduler.add_update_system("first", |events| events.push("first"));
        scheduler.add_update_system("second", |events| events.push("second"));

        let mut events = Vec::new();
        scheduler.run_update(&mut events);

        assert_eq!(events, vec!["first", "second"]);
    }
}
