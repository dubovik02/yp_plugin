use std::{ffi::c_char};

const DEFAULT_RADIUS: u32 = 5;  
const DEFAULT_ITERATIONS: u32 = 3;

pub struct AlgProperties {
    pub radius: u32,
    iterations: u32,
}

/// UNSAFE!
/// rgba_data - не нулевой указатель
/// width - ширина изображения в пикселях. Целое, больше нуля
/// height - высота изображения в пикселях. Целое, больше нуля
/// params - не нулевая С-строка парметров, разделенных запятой (CSV-строка)
#[unsafe(no_mangle)]
extern "C" fn process_image(
        width: u32,
        height: u32,
        rgba_data: *mut u8,
        params: *const c_char
) {

    //Проверка параметров вызова
    if !check_img_params(width, height) { return }; 
    let params = get_alg_params(params);

    let length = (width * height * 4) as usize;

    let pic_arr = unsafe {
        std::slice::from_raw_parts_mut(rgba_data, length)
    };
    blur(pic_arr, width, height, params.radius, params.iterations);
}

fn blur(src_img: &mut [u8], width: u32, height: u32, radius: u32, iterations: u32) {

    let mut src_vec: Vec<u8> = src_img.to_vec();

    for i in 0..iterations {
        let mut result_vec: Vec<u8> = vec![0u8; src_vec.len()];
        result_vec = process_blur(src_vec.clone(), width, height, radius);
        std::mem::swap(&mut src_vec, &mut result_vec);
    }
    
    src_img.copy_from_slice(&src_vec);
}

fn process_blur(src_vec: Vec<u8>, width: u32, height: u32, radius: u32) -> Vec<u8> {

    let mut result_vec: Vec<u8> = vec![0u8; src_vec.len()];
    let width_i = width as i64;
    let height_i = height as i64;
    let radius_i = radius as i64;

    for py in 0..height_i {
        for px in 0..width_i {
            let x0 = (px - radius_i).max(0);
            let x1 = (px + radius_i).min(width_i - 1);

            let y0 = (py - radius_i).max(0);
            let y1 = (py + radius_i).min(height_i - 1);

            let count = ((x1 - x0 + 1) * (y1 - y0 + 1)) as u64;

            let mut sums = [0u64; 4];
            for sy in y0..=y1 {
                for sx in x0..=x1 {
                    let idx = (sy * width_i + sx) as usize * 4;
                    for c in 0..4 {
                        sums[c] += src_vec[idx + c] as u64;
                    }
                }
            }
            let out_idx = (py * width_i + px) as usize * 4;
            for c in 0..4 {
                result_vec[out_idx + c] = (sums[c] / count) as u8;
            }
        }
    }

    result_vec
}

fn check_img_params(width: u32, height: u32) -> bool {
    let mut result = true;

    result = result && (width > 1);
    result = result && (height > 1);

    let data_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4));
    if data_len.is_some() {
        result
    } else {
        false
    }
    
}

fn get_alg_params(params: *const c_char) -> AlgProperties {

    let def_props = AlgProperties {
        radius: DEFAULT_RADIUS,
        iterations: DEFAULT_ITERATIONS,
    };

    let params_str = if params.is_null() {
        ""
    } else {
        // UNSAFE! Требуется не нулевой указатель на валидную С-строку
        match unsafe { std::ffi::CStr::from_ptr(params) }.to_str() {
            Ok(params) => params,
            Err(_) => "",
        }
    };

    if params_str.is_empty() {
        return def_props;
    };

    let params_arr: Vec<&str> = params_str
            .split(",")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

    if params_arr.len() < 2 {
        return def_props;
    }

    match params_arr[0].trim().parse::<u32>() {
        Ok(radius) => {
            match params_arr[1].trim().parse::<u32>() {
                Ok(iterations) => AlgProperties {
                    radius,
                    iterations
                },
                Err(_) => def_props
            }
        }
        Err(_) => def_props
    }

}