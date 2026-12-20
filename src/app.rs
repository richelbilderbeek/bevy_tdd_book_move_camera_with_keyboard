use bevy::prelude::*;

#[derive(Component)]
pub struct Player;

pub fn create_app() -> App {
    let mut app = App::new();

    // Only add this plugin in testing.
    // The main app will assume it to be absent
    //
    // The function 'try_add_plugins' 
    // (https://github.com/bevyengine/bevy/discussions/15802#discussioncomment-10898148)
    // will make this if obsolete and increase code coverage.
    // Thanks mgi388 for pointing this out
    if cfg!(test) {
        app.add_plugins(bevy::input::InputPlugin);
    }
    app.add_systems(Startup, (add_camera, add_player));
    app.add_systems(Update, respond_to_keyboard);

    // Do not do update, as this will disallow to do more steps
    // app.update(); //Don't!
    app
}

fn add_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn add_player(mut commands: Commands) {
    commands.spawn((
        Sprite::default(),
        Transform {
            scale: Vec3::new(64.0, 32.0, 1.0),
            ..default()
        },
        Player,
    ));
}

#[cfg(test)]
fn get_camera_position(app: &mut App) -> Vec2 {
    let mut query = app.world_mut().query::<(&Transform, &Camera)>();
    let (transform, _) = query.single(app.world()).unwrap();
    transform.translation.xy()
}

#[cfg(test)]
fn get_camera_rotation(app: &mut App) -> f32 {
    let mut query = app.world_mut().query::<(&Transform, &Camera)>();
    let (transform, _) = query.single(app.world()).unwrap();
    transform.rotation.z
}

#[cfg(test)]
fn get_camera_zoom(app: &mut App) -> f32 {
    let mut query = app
        .world_mut()
        .query::<(&Projection, &Camera)>();
    let (projection, _) = query.single(app.world()).unwrap();
    let Projection::Orthographic(projection) = projection else {
        panic!("The camera must have an orthographic projection");
    };
    projection.scale
}

#[cfg(test)]
fn get_player_position(app: &mut App) -> Vec2 {
    let mut query = app.world_mut().query::<(&Transform, &Player)>();
    let (transform, _) = query.single(app.world()).unwrap();
    transform.translation.xy()
}

#[cfg(test)]
fn get_player_size(app: &mut App) -> Vec2 {
    let mut query = app.world_mut().query::<(&Transform, &Player)>();
    let (transform, _) = query.single(app.world()).unwrap();
    transform.scale.xy()
}

#[cfg(test)]
fn count_n_cameras(app: &mut App) -> usize {
    let mut query = app.world_mut().query::<&Camera>();
    query.iter(app.world()).len()
}

fn respond_to_keyboard(
    mut query: Query<(&mut Transform, &mut Projection, &Camera)>,
    input: Res<ButtonInput<KeyCode>>,
) {
    let (mut transform, mut projection, _) = query.single_mut().unwrap();
    let Projection::Orthographic(projection) = projection.as_mut() else {
        panic!("The camera must have an orthographic projection");
    };
    use bevy::input::keyboard::KeyCode;
    if input.pressed(KeyCode::ArrowRight) {
        transform.translation.x += 1.0;
    }
    if input.pressed(KeyCode::ArrowLeft) {
        transform.translation.x -= 1.0;
    }
    if input.pressed(KeyCode::ArrowUp) {
        transform.translation.y += 1.0;
    }
    if input.pressed(KeyCode::ArrowDown) {
        transform.translation.y -= 1.0;
    }
    if input.pressed(KeyCode::KeyQ) {
        transform.rotate_z(-0.1);
    }
    if input.pressed(KeyCode::KeyE) {
        transform.rotate_z(0.1);
    }
    if input.pressed(KeyCode::KeyW) {
        projection.scale /= 1.1
    }
    if input.pressed(KeyCode::KeyS) {
        projection.scale *= 1.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_app_has_no_cameras() {
        let mut app = App::new();
        assert_eq!(count_n_cameras(&mut app), 0);
    }

    #[test]
    fn test_can_create_app() {
        let _app = create_app();
    }

    #[test]
    fn test_create_app_has_a_moving_camera() {
        let mut app = create_app();
        app.update();
        assert_eq!(count_n_cameras(&mut app), 1);
    }

    #[test]
    fn test_player_is_at_origin() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_player_position(&mut app), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_player_has_a_custom_size() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_player_size(&mut app), Vec2::new(64.0, 32.0));
    }

    #[test]
    fn test_camera_is_at_origin() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_position(&mut app), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_camera_is_not_rotated_at_start() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_rotation(&mut app), 0.0);
    }

    #[test]
    fn test_camera_is_not_zoomed_in_or_out_at_start() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_zoom(&mut app), 1.0);
    }

    #[test]
    fn test_camera_moves_when_pressed_up() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_position(&mut app), Vec2::new(0.0, 0.0));

        // Press the key
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ArrowUp);
        app.update();
        assert_ne!(get_camera_position(&mut app), Vec2::new(0.0, 0.0));
    }
    #[test]
    fn test_camera_moves_when_pressed_right() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_position(&mut app), Vec2::new(0.0, 0.0));

        // Press the key
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ArrowRight);
        app.update();
        assert_ne!(get_camera_position(&mut app), Vec2::new(0.0, 0.0));
    }
    #[test]
    fn test_camera_moves_when_pressed_down() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_position(&mut app), Vec2::new(0.0, 0.0));

        // Press the key
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ArrowDown);
        app.update();
        assert_ne!(get_camera_position(&mut app), Vec2::new(0.0, 0.0));
    }
    #[test]
    fn test_camera_moves_when_pressed_left() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_position(&mut app), Vec2::new(0.0, 0.0));

        // Press the key
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ArrowLeft);
        app.update();
        assert_ne!(get_camera_position(&mut app), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_camera_rotates_when_pressed_q() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_rotation(&mut app), 0.0);

        // Press the key
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyQ);
        app.update();

        assert_ne!(get_camera_rotation(&mut app), 0.0);
    }

    #[test]
    fn test_camera_rotates_when_pressed_e() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_rotation(&mut app), 0.0);

        // Press the key
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();

        assert_ne!(get_camera_rotation(&mut app), 0.0);
    }

    #[test]
    fn test_camera_zooms_in_when_pressed_w() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_zoom(&mut app), 1.0);

        // Press the key
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        app.update();

        assert!(get_camera_zoom(&mut app) < 1.0);
    }
    #[test]
    fn test_camera_zoom_out_when_pressed_s() {
        let mut app = create_app();
        app.update();
        assert_eq!(get_camera_zoom(&mut app), 1.0);

        // Press the key
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyS);
        app.update();

        assert!(get_camera_zoom(&mut app) > 1.0);
    }
}
