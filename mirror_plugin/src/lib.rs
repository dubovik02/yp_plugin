use std::{ffi::c_char};

const DEFAULT_HOR_MIRRORING: bool = false;  
const DEFAULT_VER_MIRRORING: bool = true;  

pub struct AlgProperties {
    pub horizontal: bool,
    pub vertical: bool,
}

/// # SAFETY
/// rgba_data - не нулевой указатель
/// width - ширина изображения в пикселях. Целое, больше нуля
/// height - высота изображения в пикселях. Целое, больше нуля
/// params - не нулевая С-строка парметров, разделенных запятой (CSV-строка)
#[unsafe(no_mangle)]
unsafe extern "C" fn process_image(
        width: u32,
        height: u32,
        rgba_data: *mut u8,
        params: *const c_char
) {

    //Проверка параметров вызова - при неудаче плагин не работает
    if rgba_data.is_null() { return };
    if !check_img_params(width, height) { return }; 
    let params = get_alg_params(params);

    let length = (width * height * 4) as usize;

    let pic_arr = unsafe {
        std::slice::from_raw_parts_mut(rgba_data, length)
    };
    mirror(pic_arr, width, height, params);
}

fn mirror(src_img: &mut [u8], width: u32, height: u32, params: AlgProperties) {

    process_mirror(src_img, width, height, params);

}

fn process_mirror(src_img: &mut [u8], width: u32, height: u32, params: AlgProperties) {

    if params.horizontal {
        mirror_horizontal(src_img, width, height);
    }
    if params.vertical {
        mirror_vertical(src_img, width, height);
    }

}

fn mirror_horizontal(src_img: &mut [u8], width: u32, height: u32) {
    let w = width as usize;
    let h = height as usize;

    for row in 0..h {
        let row_start = row * w * 4;
        let mut left = 0usize;
        let mut right = w.saturating_sub(1);
        
        while left < right {
            for c in 0..4 {
                src_img.swap(row_start + left * 4 + c, row_start + right * 4 + c);
            }
            left += 1;
            right -= 1;
        }
    }
}

fn mirror_vertical(src_img: &mut [u8], width: u32, height: u32) {
    let width_u = width as usize;
    let height_u = height as usize;

    let row_bytes = width_u * 4;
    let mut top = 0usize;
    let mut bottom = height_u.saturating_sub(1);

    while top < bottom {
        for i in 0..row_bytes {
            src_img.swap(top * row_bytes + i, bottom * row_bytes + i);
        }
        top += 1;
        bottom -= 1;
    }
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

unsafe fn get_alg_params(params: *const c_char) -> AlgProperties {

    let def_props = AlgProperties {
        horizontal: DEFAULT_HOR_MIRRORING,
        vertical: DEFAULT_VER_MIRRORING
    };

    let params_str = if params.is_null() {
        ""
    } else {
        // SAFETY: Требуется не нулевой указатель на валидную С-строку
        match unsafe { std::ffi::CStr::from_ptr(params) }.to_str() {
            Ok(params) => params,
            Err(_) => "",
        }
    };

    let params_str = params_str.to_lowercase();

    if params_str.is_empty() {
        return def_props;
    };

    let params_arr: Vec<&str> = params_str
            .split(",")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

    if params_arr.len() < 4 {
        return def_props;
    }

    match params_arr[2].trim().parse::<bool>() {
        Ok(horizontal) => {
            match params_arr[3].trim().parse::<bool>() {
                Ok(vertical) => AlgProperties {
                    horizontal,
                    vertical
                },
                Err(_) => def_props
            }
        }
        Err(_) => def_props
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: u32 = 3;
    const HEIGHT: u32 = 3;
    
    const VERTICAL_ARR:[u8; 36] = 
    [
        7, 121, 155, 255,
        8, 121, 155, 255, 
        9, 121, 155, 249,
        4, 121, 155, 255, 
        5, 121, 155, 255, 
        6, 121, 155, 255, 
        1, 119, 154, 126,  
        2, 121, 155, 249,
        3, 121, 155, 255, 
    ];

    const BASE_ARR: [u8; 36] = 
    [
        1, 119, 154, 126, 
        2, 121, 155, 249, 
        3, 121, 155, 255, 
        4, 121, 155, 255, 
        5, 121, 155, 255, 
        6, 121, 155, 255, 
        7, 121, 155, 255, 
        8, 121, 155, 255,
        9, 121, 155, 249,
    ];

    const HORIZONTAL_ARR:[u8; 36] = 
    [
        3, 121, 155, 255,
        2, 121, 155, 249,
        1, 119, 154, 126, 
        6, 121, 155, 255,
        5, 121, 155, 255, 
        4, 121, 155, 255, 
        9, 121, 155, 249, 
        8, 121, 155, 255,
        7, 121, 155, 255,
    ];

    #[test]
    fn test_horizontal_mirror() {

        let horizontal_u8 = &HORIZONTAL_ARR.to_owned();

        let mut arr = BASE_ARR.to_owned();
        let arr = arr.as_mut_slice();

        mirror_horizontal(arr, WIDTH, HEIGHT);
        assert_eq!(arr, horizontal_u8);
    }

    #[test]
    fn test_vertical_mirror() {

        let vertical_u8 = &VERTICAL_ARR.to_owned();

        let mut arr = BASE_ARR.to_owned();
        let arr = arr.as_mut_slice();

        mirror_vertical(arr, WIDTH, HEIGHT);
        assert_eq!(arr, vertical_u8);
    }
}