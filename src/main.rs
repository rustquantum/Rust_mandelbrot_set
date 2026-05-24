use num::Complex;
use std::str::FromStr;
///L'ensemble de mandelbrot est une figure ou fractale
/// deduite a partir des nombre complex
fn mandelbrot(c: Complex<f64>, iterate: usize) -> Option<usize> {
    let mut z = Complex { re: 0.0, im: 0.0 };
    for i in 0..iterate {
        if z.norm_sqr() > 4.0 {
            return Some(i);
        }
        z = z * z + c;
    }
    None
}

/// la fonction ci-dessous fait la conversion entre une chaine de caractere en
/// un couple de nombre quelconque
/// ex:string_numb_pair("59x650",'x')->Option<(59,650)>
fn string_to_numb_pair<T: FromStr>(s: &str, separator: char) -> Option<(T, T)> {
    match s.find(separator) {
        None => None,
        Some(index) => match (T::from_str(&s[..index]), T::from_str(&s[index + 1..])) {
            (Ok(l), Ok(r)) => Some((l, r)),
            _ => None,
        },
    }
}

#[test]
fn test_string_to_numb_pair() {
    assert_eq!(string_to_numb_pair::<i32>("100", ','), None);
    assert_eq!(string_to_numb_pair::<i32>("100x65", 'x'), Some((100, 65)));
    assert_eq!(string_to_numb_pair::<f64>("100.0", ','), None);
    assert_eq!(
        string_to_numb_pair::<f64>("100.3x200.5", 'x'),
        Some((100.3, 200.5))
    );
}
/// cette fonction prent une de caractere du type "x,y" et la transfome
/// en un nombre complexe z=x+iy
fn numb_pair_to_complexe(s: &str) -> Option<Complex<f64>> {
    match string_to_numb_pair(s, ',') {
        Some((re, im)) => Some(Complex { re, im }),
        None => None,
    }
}
#[test]
fn test_numb_pair_to_complexe() {
    assert_eq!(
        numb_pair_to_complexe("1.25,-0.086"),
        Some(Complex {
            re: 1.25,
            im: -0.086
        })
    )
}

/// la fonction suivante va faire une projection entre le plan des
/// pixels et le plan des nombres complexes
fn pixel_to_point(
    bounds: (usize, usize),
    pixel: (usize, usize),
    pt_upper_left: Complex<f64>,
    pt_lower_right: Complex<f64>,
) -> Complex<f64> {
    let (large, hauteur) = (
        pt_lower_right.re - pt_upper_left.re,
        pt_upper_left.im - pt_lower_right.im,
    );
    Complex {
        re: pt_upper_left.re + pixel.0 as f64 * large / bounds.0 as f64,
        im: pt_upper_left.im - pixel.1 as f64 * hauteur / bounds.1 as f64,
    }
}

#[test]
fn test_pixel_to_point() {
    assert_eq!(
        pixel_to_point(
            (1000, 500),
            (50, 80),
            Complex { re: 5.0, im: 12.1 },
            Complex { re: 2.5, im: -1.0 }
        ),
        Complex {
            re: 4.875,
            im: 10.004
        }
    );
}

///La fonction ci-dessous , nous permetra de calculer les pixels
/// partant des points de l'ensemble de mandelbrot

fn render(
    pixels: &mut [(u8, u8, u8)],
    bounds: (usize, usize),
    pt_upper_left: Complex<f64>,
    pt_lower_right: Complex<f64>,
) {
    assert!(pixels.len() == bounds.0 * bounds.1);
    for ligne in 0..bounds.1 {
        for colon in 0..bounds.0 {
            let point = pixel_to_point(bounds, (colon, ligne), pt_upper_left, pt_lower_right);
            pixels[ligne * bounds.0 + colon] = match mandelbrot(point, 255) {
                None => (0, 255, 0),
                Some(count) => (0, 0, 255 - count as u8),
            };
        }
    }
}

fn vec_change(pixels: &mut Vec<(u8, u8, u8)>) -> Vec<u8> {
    let mut tab: Vec<u8> = vec![0];
    for triplet in pixels {
        let (x, y, z) = triplet;
        tab.push(*x);
        tab.push(*y);
        tab.push(*z);
    }
    tab
}

use image::ColorType;
use image::png::PNGEncoder;
use std::fs::File;

fn write_image(
    filename: &str,
    pixels: &[u8],
    bounds: (usize, usize),
) -> Result<(), std::io::Error> {
    let output = File::create(filename)?;
    let encoder = PNGEncoder::new(output);
    encoder.encode(&pixels, bounds.0 as u32, bounds.1 as u32, ColorType::RGB(8))?;
    Ok(())
}

use clap::Parser;

#[derive(Parser)]
#[command(version, about, author)]
/// Ce logiciel vous permet de generer
/// La fractale de l'ensemble de mandelbrot
/// dans un fichier image de png

struct Args {
    /// le nom du fichier
    filename: Option<String>,

    /// resolution
    resolution: Option<String>,

    /// le point superieur gauche
    upper: Option<String>,

    /// le point inferieur droite
    lower: Option<String>,
}

fn main() {
    let args = Args::parse();
    let s0 = args.filename.unwrap();
    let s1 = args.resolution.unwrap();
    let s2 = args.upper.unwrap();
    let s3 = args.lower.unwrap();

    let bounds = string_to_numb_pair(&s1, 'x').expect("erreur");
    let upper_left = numb_pair_to_complexe(&s2).expect("Erreur nombre complexe");
    let lower_right = numb_pair_to_complexe(&s3).expect("Errreur nombre complexe");
    let mut pixels = vec![(0, 0, 0); bounds.0 * bounds.1];
    render(&mut pixels, bounds, upper_left, lower_right);
    let table = vec_change(&mut pixels);
    write_image(&s0.clone(), &table, bounds).expect("erreur d'ecriture du fichier PNG");
}
