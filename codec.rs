
use csc411_image::{Read, Rgb, RgbImage, Write};
use array2::Array2;
use csc411_arith;
use crate::code2x2::{process_blocks, unpack_codeword};




pub fn compress(filename: Option<&str>) {

    //readfile 
    let img = match RgbImage::read(filename.as_deref()) {
    Ok(img) => img,
        Err(e) => {
            eprintln!("Failed to read image: {}", e);
            std::process::exit(1);
        }
    };
    let w = img.width;
    let h = img.height; 
    let og_img = Array2::from_row_major(h.try_into().unwrap(),w.try_into().unwrap(),img.pixels);  

    //trim file and convert to floating point 
    let trim_float_img = trim_float(&og_img, img.denominator as f32);
    //convert to vcd
    let vid_array = rgb_to_vid(&trim_float_img);
    //2x2 operations 
    process_blocks(&vid_array);

}

pub fn decompress(filename: Option<&str>) {

    let (compressed_data, width, height) = 
    csc411_rpegio::input_rpeg_data(filename).unwrap();

    let mut vid_img: Array2<[f32; 3]> = Array2::from_row_major(
        height,
        width,
        vec![[0.0,0.0,0.0]; height * width],
    );

    for (i, &word) in compressed_data.iter().enumerate() {
        // Determine the top-left pixel of the 2x2 block
        let row = (i / (width / 2)) * 2;
        let col = (i % (width / 2)) * 2;
        
        let word_val = u32::from_be_bytes(word);  // convert [u8;4] → u32
        let (a, b, c, d, pb_index, pr_index) = unpack_codeword(word_val);

        let pb = csc411_arith::chroma_of_index(pb_index);
        let pr = csc411_arith::chroma_of_index(pr_index);

        let y_vals = [
            a - b - c + d,
            a - b + c - d,
            a + b - c - d,
            a + b + c + d,
        ];

        vid_img.set(row, col, [y_vals[0], pb, pr]);
        vid_img.set(row, col + 1, [y_vals[1], pb, pr]);
        vid_img.set(row + 1, col, [y_vals[2], pb, pr]);
        vid_img.set(row + 1, col + 1, [y_vals[3], pb, pr]);


    }

    let rgb_float_img = vid_to_rgb(&vid_img);

        let rgb_pixels: Vec<Rgb> = rgb_float_img
            .iter_row_major()
            .map(|(_, _, px)| Rgb {
            red: (px[0] * 255.0).round() as u16,
            green: (px[1] * 255.0).round() as u16,
            blue: (px[2] * 255.0).round() as u16,
         })
            .collect();

        let rgb_img = RgbImage {
            pixels: rgb_pixels,
            width:  width.try_into().unwrap(),
            height:  height.try_into().unwrap(),
            denominator: 255,
        };

    rgb_img.write(None).unwrap();

}



//////////////  compression functions \\\\\\\\\\\\\\\\\\\\\\\
/// 
/// Trims an image so its width and height are even, and converts pixel values to floating-point.
/// The function returns a new `Array2<[f32; 3]>` where each element is an array of
/// three floats `[r, g, b]` representing a normalized pixel.
fn trim_float(src: &Array2<Rgb>, denom: f32) -> Array2<[f32; 3]>{
    
    let height = src.height();
    let width = src.width();
    
    let new_h = if height % 2 == 0 { height } else { height - 1 };
    let new_w = if width % 2 == 0 { width } else { width - 1 };

    // let mut vals = vec![Rgb { red: 0, green: 0, blue: 0 }; h * w];

    let trimed_float: Vec<[f32; 3]> = src
        .iter_row_major()
        .filter_map(|(r, c, px)| {
            if r < new_h && c < new_w {
                Some([
                    px.red as f32 / denom,
                    px.green as f32 / denom,
                    px.blue as f32 / denom,
                ])
            } else {
                None
            }
        })
        .collect();

    Array2::<[f32; 3]>::from_row_major(new_h, new_w, trimed_float)

}

/// Converts normalized RGB pixels (0.0–1.0) to YPbPr (component video) color space.
/// Returns a new Array2 with the same dimensions as the input.
fn rgb_to_vid(src: &Array2<[f32; 3]>) -> Array2<[f32; 3]> {

    let temp: Vec<[f32; 3]> = src
        .iter_row_major()
        .map(|(_,_, px)| {
            let r = px[0];
            let g = px[1];
            let b = px[2];
        
            let y = 0.299 * r + 0.587 * g + 0.114 * b;
            let pb = -0.168736 * r- 0.331264 * g + 0.5 * b;
            let pr = 0.5 * r- 0.418688 * g- 0.081312 * b;

             [y, pb, pr]

        }).collect();

        Array2::from_row_major(src.height(), src.width(), temp)

}



//////////////  decompression functions \\\\\\\\\\\\\\\\\\\\\\\

fn vid_to_rgb(src: &Array2<[f32; 3]>) -> Array2<[f32; 3]> {

    let temp: Vec<[f32; 3]> = src
        .iter_row_major()
        .map(|(_,_, px)| {
            let y = px[0];
            let pb = px[1];
            let pr = px[2];
        
            let r = y + 1.402 * pr;
            let g = y - 0.344136 * pb - 0.714136 * pr;
            let b = y + 1.772 * pb;

            [
                r.clamp(0.0, 1.0),
                g.clamp(0.0, 1.0),
                b.clamp(0.0, 1.0)
            ]

        }).collect();

        Array2::from_row_major(src.height(), src.width(), temp)

}

/*fn clamp_to_u16(val: f32) -> u16 {
    (val.clamp(0.0, 1.0) * 255.0).round() as u16
} */



