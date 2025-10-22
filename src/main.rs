use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::PathBuf,
};

use clap::Parser;
use image::RgbaImage;

#[derive(Parser)]
struct Args {
    #[arg(short)]
    source: PathBuf,

    #[arg(short)]
    destination: PathBuf,

    #[arg(short)]
    name: String,
}

fn main() {
    let Args {
        source,
        destination,
        name,
    } = Parser::parse();

    let images = fs::read_dir(source)
        .unwrap()
        .filter_map(|file| {
            let path = file.ok()?.path();
            if !path.is_file() || path.extension()?.to_str()? != "png" {
                return None;
            }
            let image = image::open(path).ok()?.to_rgba8();
            Some(image)
        })
        .collect::<Vec<_>>();

    let n = images.len();
    let mut images = images.into_iter();

    let num_sheets = n / 69 + if n % 69 != 0 { 1 } else { 0 };

    let cards_per_sheet = n / num_sheets;
    let num_overflow = n % num_sheets;

    let mut sheets = Vec::<Vec<RgbaImage>>::new();

    for s in 0..num_sheets {
        let num_in_sheet = cards_per_sheet + if s < num_overflow { 1 } else { 0 };

        let sheet = images.by_ref().take(num_in_sheet).collect::<Vec<_>>();

        sheets.push(sheet);
    }

    let mut sheet_size_table = BTreeMap::new();

    for i in 1_u32..10 {
        for j in 1..7 {
            let size = i * j - 1;
            if !sheet_size_table.contains_key(&size) {
                sheet_size_table.insert(size, (i, j));
            }
        }
    }

    for (s, sheet) in sheets.into_iter().enumerate() {
        let img_width = sheet[0].width();
        let img_height = sheet[0].height();

        let (_, &(x, y)) = sheet_size_table
            .iter()
            .find(|&(&size, _)| size >= sheet.len() as u32)
            .unwrap();
        let mut canvas = RgbaImage::new(x * img_width, y * img_height);

        let mut images = sheet.into_iter();

        'outer: for y in 0..y {
            for x in 0..x {
                let ox = x * img_width;
                let oy = y * img_height;

                let Some(image) = images.next() else {
                    break 'outer;
                };

                for i in 0..img_width {
                    for j in 0..img_height {
                        *canvas.get_pixel_mut(ox + i, oy + j) = *image.get_pixel(i, j);
                    }
                }
            }
        }

        canvas
            .save(destination.join(format!("{name}-{s}.png")))
            .unwrap();
    }
}
