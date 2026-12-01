//! Page-specific artwork and localized motion for the polished frontend.
use super::*;
use bevy::{
    render::render_resource::AsBindGroup, shader::ShaderRef, ui_render::prelude::UiMaterial,
};

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub(super) struct AnimatedArt {
    #[uniform(0)]
    pub foliage: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub image: Handle<Image>,
}

impl UiMaterial for AnimatedArt {
    fn fragment_shader() -> ShaderRef {
        "shaders/menu_art.wesl".into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Picture {
    Splash,
    Main,
    Rider,
    Street,
    Courses,
    Garage,
    Bar,
    Starting,
    Results,
    Won,
    Lost,
    Wrecked,
    Busted,
    Hills,
}

impl Picture {
    pub(super) const FILES: [&str; 14] = [
        "splash", "main", "riders", "hub", "courses", "garage", "hangout", "loading", "results",
        "won", "lost", "wrecked", "busted", "hills",
    ];

    pub(super) fn for_page(page: Page, course: Option<Course>, race: &Race) -> Self {
        match page {
            Page::Splash => Self::Splash,
            Page::Rider => Self::Rider,
            Page::Street => Self::Street,
            Page::Courses if course == Some(Course::Hills) => Self::Hills,
            Page::Courses => Self::Courses,
            Page::Garage => Self::Garage,
            Page::Bar | Page::Portrait => Self::Bar,
            Page::Starting => Self::Starting,
            Page::Results if race.player_wasted.is_some() => Self::Wrecked,
            Page::Results if race.arrested => Self::Busted,
            Page::Results if race.place == 1 => Self::Won,
            Page::Results if race.place > 3 => Self::Lost,
            Page::Results => Self::Results,
            _ => Self::Main,
        }
    }

    // Center and radii in source-image UV space. Indoor scenes and the paper
    // course map use a static image node.
    pub(super) fn foliage(self) -> Option<Vec4> {
        let (x, y, rx, ry) = match self {
            Self::Hills => (0.15, 0.075, 0.29, 0.20),
            Self::Splash => (0.10, 0.065, 0.15, 0.14),
            Self::Main | Self::Rider => (0.10, 0.035, 0.16, 0.11),
            Self::Street => (0.16, 0.025, 0.20, 0.08),
            Self::Starting => (0.91, 0.41, 0.14, 0.20),
            Self::Results | Self::Won | Self::Busted => (0.13, 0.04, 0.17, 0.10),
            Self::Wrecked => (0.18, 0.035, 0.21, 0.095),
            _ => return None,
        };
        Some(Vec4::new(x, y, rx, ry))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rr_core::race::WasteCause;

    #[test]
    fn hills_selection_and_race_outcomes_choose_their_own_art() {
        let mut race = Race {
            place: 1,
            ..default()
        };
        assert_eq!(
            Picture::for_page(Page::Courses, Some(Course::Hills), &race),
            Picture::Hills
        );
        assert_eq!(Picture::for_page(Page::Results, None, &race), Picture::Won);
        race.place = 3;
        assert_eq!(
            Picture::for_page(Page::Results, None, &race),
            Picture::Results
        );
        race.place = 4;
        assert_eq!(Picture::for_page(Page::Results, None, &race), Picture::Lost);
        race.arrested = true;
        assert_eq!(
            Picture::for_page(Page::Results, None, &race),
            Picture::Busted
        );
        race.player_wasted = Some((WasteCause::Bike, 1.0));
        assert_eq!(
            Picture::for_page(Page::Results, None, &race),
            Picture::Wrecked
        );
        assert_eq!(Picture::FILES[Picture::Hills as usize], "hills");
    }
}
