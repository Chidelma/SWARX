use gtk::cairo::{Context, Error, FontSlant, FontWeight, Format, ImageSurface};

use crate::linux::TrayRows;

pub struct TrayBadge;

impl TrayBadge {
    const SIZE: i32 = 64;
    const EDGE: f64 = 64.0;
    const PADDING: f64 = 5.0;
    const RADIUS: f64 = 14.0;
    const SINGLE_ROW_SIZE: f64 = 30.0;
    const TOP_SIZE: f64 = 26.0;
    const BOTTOM_SIZE: f64 = 19.0;
    const TOP_CENTER: f64 = 22.0;
    const BOTTOM_CENTER: f64 = 46.0;
    const BACKGROUND: [f64; 4] = [0.12, 0.12, 0.12, 0.92];
    const FONT: &'static str = "Sans";
    const FULL: u16 = 255;

    #[must_use]
    pub fn render(rows: &TrayRows) -> Vec<ksni::Icon> {
        match Self::draw(rows) {
            Ok(icon) => vec![icon],
            Err(error) => {
                eprintln!("Swarx could not draw its tray badge: {error}");
                Vec::new()
            }
        }
    }

    fn draw(rows: &TrayRows) -> Result<ksni::Icon, Error> {
        let surface = ImageSurface::create(Format::ARgb32, Self::SIZE, Self::SIZE)?;
        let context = Context::new(&surface)?;
        Self::fill_background(&context)?;
        context.select_font_face(Self::FONT, FontSlant::Normal, FontWeight::Bold);
        Self::draw_rows(&context, rows)?;
        drop(context);
        surface.flush();
        Self::icon(surface)
    }

    fn fill_background(context: &Context) -> Result<(), Error> {
        let [red, green, blue, alpha] = Self::BACKGROUND;
        context.set_source_rgba(red, green, blue, alpha);
        let edge = Self::EDGE;
        let radius = Self::RADIUS;
        context.new_sub_path();
        context.arc(
            edge - radius,
            radius,
            radius,
            -std::f64::consts::FRAC_PI_2,
            0.0,
        );
        context.arc(
            edge - radius,
            edge - radius,
            radius,
            0.0,
            std::f64::consts::FRAC_PI_2,
        );
        context.arc(
            radius,
            edge - radius,
            radius,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
        );
        context.arc(
            radius,
            radius,
            radius,
            std::f64::consts::PI,
            3.0 * std::f64::consts::FRAC_PI_2,
        );
        context.close_path();
        context.fill()
    }

    fn draw_rows(context: &Context, rows: &TrayRows) -> Result<(), Error> {
        if rows.bottom.is_empty() {
            return Self::draw_text(
                context,
                &rows.top,
                rows.top_color,
                Self::SINGLE_ROW_SIZE,
                Self::EDGE / 2.0,
            );
        }
        Self::draw_text(
            context,
            &rows.top,
            rows.top_color,
            Self::TOP_SIZE,
            Self::TOP_CENTER,
        )?;
        Self::draw_text(
            context,
            &rows.bottom,
            rows.bottom_color,
            Self::BOTTOM_SIZE,
            Self::BOTTOM_CENTER,
        )
    }

    fn draw_text(
        context: &Context,
        text: &str,
        color: [f64; 3],
        size: f64,
        center: f64,
    ) -> Result<(), Error> {
        let [red, green, blue] = color;
        context.set_source_rgb(red, green, blue);
        context.set_font_size(Self::fitted_size(context, text, size)?);
        let extents = context.text_extents(text)?;
        context.move_to(
            (Self::EDGE - extents.width()) / 2.0 - extents.x_bearing(),
            center - (extents.y_bearing() + extents.height() / 2.0),
        );
        context.show_text(text)
    }

    fn fitted_size(context: &Context, text: &str, size: f64) -> Result<f64, Error> {
        context.set_font_size(size);
        let width = context.text_extents(text)?.width();
        let room = Self::EDGE - Self::PADDING * 2.0;
        if width <= room {
            return Ok(size);
        }
        Ok(size * room / width)
    }

    fn icon(surface: ImageSurface) -> Result<ksni::Icon, Error> {
        let data = surface.take_data().map_err(|_| Error::SurfaceFinished)?;
        Ok(ksni::Icon {
            width: Self::SIZE,
            height: Self::SIZE,
            data: data.chunks_exact(4).flat_map(Self::network_order).collect(),
        })
    }

    fn network_order(pixel: &[u8]) -> [u8; 4] {
        match *pixel {
            [blue, green, red, alpha] => [
                alpha,
                Self::straight(red, alpha),
                Self::straight(green, alpha),
                Self::straight(blue, alpha),
            ],
            _ => [0; 4],
        }
    }

    fn straight(channel: u8, alpha: u8) -> u8 {
        if alpha == 0 {
            return 0;
        }
        u8::try_from(u16::from(channel) * Self::FULL / u16::from(alpha)).unwrap_or(u8::MAX)
    }
}
