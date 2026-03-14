use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::window::WindowMode;
use rand::*;
use delaunator::{Point, triangulate};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, update)
        .run();
}

const POINTS: i32 = 500;
const MAX_VELOCITY: f32 = 0.05;

const START_COLOR: bevy::prelude::LinearRgba = LinearRgba::rgb(0.14, 0.83, 0.81);
const END_COLOR: bevy::prelude::LinearRgba = LinearRgba::rgb(0.4, 0.14, 0.83);

//const START_COLOR: bevy::prelude::LinearRgba = LinearRgba::rgb(1.0, 1.0, 1.0);
//const END_COLOR: bevy::prelude::LinearRgba = LinearRgba::rgb(0.0, 0.0, 0.0);


#[derive(Component)]
struct Velocity{
    velocity: Vec2
}

#[derive(Component)]
struct Line{}






fn setup(
    mut commands: Commands, 
    window: Query<&Window, With<PrimaryWindow>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d::default());



    let mut rng = rand::rng();
    let window = window.single().unwrap();


    let width = window.width() as i32;
    let height = window.height() as i32;

    for _i in 0..POINTS{
        let x = rng.random_range(-width / 2..=width / 2) as f32;
        let y = rng.random_range(-height / 2..=height / 2) as f32;
        let vel_x = rng.random_range(-MAX_VELOCITY..MAX_VELOCITY) as f32;
        let vel_y = rng.random_range(-MAX_VELOCITY..MAX_VELOCITY) as f32;
        




        commands.spawn((
            Velocity{velocity: Vec2::new(vel_x, vel_y)},
            Mesh2d(meshes.add(Circle::new(2.0))),
            MeshMaterial2d(materials.add(ColorMaterial::from(Color::BLACK))),
            Transform::from_xyz(x, y, 5.0)
        ));


    }

}



fn update(
    mut commands: Commands, 
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    mut points: Query<(&mut Transform, &Velocity)>,
    mut lines: Query<Entity, With<Line>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
){

    for line in lines.iter_mut(){
        commands.entity(line).despawn();
    }


    let mut window = window.single_mut().unwrap();

    if keyboard_input.just_pressed(KeyCode::F11) {
        if window.mode == WindowMode::Windowed{
            window.mode = WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current);
        }else{
            window.mode = WindowMode::Windowed;
        }
        
    }

    let width = window.width();
    let height = window.height();

    for mut point in points.iter_mut(){
        point.0.translation.x += point.1.velocity.x;
        point.0.translation.y += point.1.velocity.y;

        if point.0.translation.x > width / 2.0{
            point.0.translation.x = -width/2.0;
        }
        else if point.0.translation.x < -width / 2.0{
            point.0.translation.x = width/2.0;
        }

        if point.0.translation.y > height / 2.0{
            point.0.translation.y = -height/2.0;
        }
        else if point.0.translation.y < -height / 2.0{
            point.0.translation.y = height/2.0;
        }
    }




    let mut triangulation_points = vec![];
    for point in points.iter(){
        triangulation_points.push(Point{ x: point.0.translation.x as f64, y: point.0.translation.y as f64});
    }
    triangulation_points.push(Point{ x: (-width / 2.0) as f64, y: (height / 2.0) as f64 });
    triangulation_points.push(Point{ x: (width / 2.0) as f64, y: (height / 2.0) as f64 });
    triangulation_points.push(Point{ x: (-width / 2.0) as f64, y: (-height / 2.0) as f64 });
    triangulation_points.push(Point{ x: (width / 2.0) as f64, y: (-height / 2.0) as f64 });

    let triangulated = triangulate(&triangulation_points);

    for i in (0..triangulated.triangles.len()).step_by(3){
        

        let t = ((((triangulation_points[triangulated.triangles[i]].y + triangulation_points[triangulated.triangles[i + 1]].y + triangulation_points[triangulated.triangles[i + 2]].y) / 3.0) + height as f64 / 2.0 as f64 )/ height as f64) as f32;
        let mixed = START_COLOR.mix(&END_COLOR, t);
        let color: Color = mixed.into();

        commands.spawn((
            Line{},
            Mesh2d(meshes.add(Triangle2d::new(
                Vec2::new(triangulation_points[triangulated.triangles[i]].x as f32, triangulation_points[triangulated.triangles[i]].y as f32),
                Vec2::new(triangulation_points[triangulated.triangles[i + 1]].x as f32, triangulation_points[triangulated.triangles[i + 1]].y as f32),
                Vec2::new(triangulation_points[triangulated.triangles[i + 2]].x as f32, triangulation_points[triangulated.triangles[i + 2]].y as f32),
            ))),
            MeshMaterial2d(materials.add(ColorMaterial::from(color)))
        ));
    }






    

}
