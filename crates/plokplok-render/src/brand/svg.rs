//! Deterministic pure-vector SVG emitters for official PlokPlok brand assets.

/// Returns the Hero-tier master vector brand mark (`assets/brand/plokplok.svg`, `512x512`).
pub fn master_svg() -> &'static str {
    concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 512 512\" width=\"512\" height=\"512\" role=\"img\" aria-label=\"PlokPlok Logo\">\n",
        "  <defs>\n",
        "    <linearGradient id=\"flapTop\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\n",
        "      <stop offset=\"0%\" stop-color=\"#1B1B20\"/>\n",
        "      <stop offset=\"100%\" stop-color=\"#16161A\"/>\n",
        "    </linearGradient>\n",
        "    <linearGradient id=\"flapBottom\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\n",
        "      <stop offset=\"0%\" stop-color=\"#131316\"/>\n",
        "      <stop offset=\"100%\" stop-color=\"#0F0F12\"/>\n",
        "    </linearGradient>\n",
        "    <clipPath id=\"tileClip\">\n",
        "      <rect x=\"30.72\" y=\"30.72\" width=\"450.56\" height=\"450.56\" rx=\"94.62\"/>\n",
        "    </clipPath>\n",
        "  </defs>\n",
        "  <g clip-path=\"url(#tileClip)\">\n",
        "    <rect x=\"30.72\" y=\"30.72\" width=\"450.56\" height=\"450.56\" fill=\"#141416\"/>\n",
        "    <rect x=\"30.72\" y=\"30.72\" width=\"450.56\" height=\"225.28\" fill=\"url(#flapTop)\"/>\n",
        "    <rect x=\"30.72\" y=\"256\" width=\"450.56\" height=\"225.28\" fill=\"url(#flapBottom)\"/>\n",
        "    <rect x=\"134.3\" y=\"39.9\" width=\"243.4\" height=\"2.6\" rx=\"1.3\" fill=\"#FFFFFF\" fill-opacity=\"0.09\"/>\n",
        "    <rect x=\"249.86\" y=\"73.5\" width=\"12.28\" height=\"36.86\" rx=\"6.14\" fill=\"#63636E\"/>\n",
        "    <rect x=\"249.86\" y=\"401.64\" width=\"12.28\" height=\"36.86\" rx=\"6.14\" fill=\"#63636E\"/>\n",
        "    <circle cx=\"338.23\" cy=\"113.58\" r=\"5.12\" fill=\"#4A4A54\"/>\n",
        "    <circle cx=\"398.42\" cy=\"173.77\" r=\"5.12\" fill=\"#4A4A54\"/>\n",
        "    <circle cx=\"398.42\" cy=\"338.23\" r=\"5.12\" fill=\"#4A4A54\"/>\n",
        "    <circle cx=\"338.23\" cy=\"398.42\" r=\"5.12\" fill=\"#4A4A54\"/>\n",
        "    <circle cx=\"173.77\" cy=\"398.42\" r=\"5.12\" fill=\"#4A4A54\"/>\n",
        "    <circle cx=\"113.58\" cy=\"338.23\" r=\"5.12\" fill=\"#4A4A54\"/>\n",
        "    <circle cx=\"113.58\" cy=\"173.77\" r=\"5.12\" fill=\"#4A4A54\"/>\n",
        "    <circle cx=\"173.77\" cy=\"113.58\" r=\"5.12\" fill=\"#4A4A54\"/>\n",
        "    <rect x=\"30.72\" y=\"246.78\" width=\"450.56\" height=\"18.44\" fill=\"#050506\"/>\n",
        "    <rect x=\"48.74\" y=\"265.22\" width=\"414.52\" height=\"3.07\" fill=\"#27272D\"/>\n",
        "    <rect x=\"37.48\" y=\"234.33\" width=\"24.78\" height=\"43.34\" rx=\"8.67\" fill=\"#050506\"/>\n",
        "    <rect x=\"449.74\" y=\"234.33\" width=\"24.78\" height=\"43.34\" rx=\"8.67\" fill=\"#050506\"/>\n",
        "  </g>\n",
        "  <rect x=\"34.3\" y=\"34.3\" width=\"443.4\" height=\"443.4\" rx=\"91.04\" fill=\"none\" stroke=\"#2A2A2E\" stroke-width=\"7.17\"/>\n",
        "  <g stroke-linecap=\"round\" stroke-linejoin=\"round\">\n",
        "    <line x1=\"256\" y1=\"262.14\" x2=\"162.64\" y2=\"203.78\" stroke=\"#000000\" stroke-opacity=\"0.44\" stroke-width=\"29.7\"/>\n",
        "    <line x1=\"256\" y1=\"262.14\" x2=\"388.43\" y2=\"179.38\" stroke=\"#000000\" stroke-opacity=\"0.44\" stroke-width=\"24.58\"/>\n",
        "    <line x1=\"256\" y1=\"256\" x2=\"162.64\" y2=\"197.64\" stroke=\"#E4E4E7\" stroke-width=\"29.7\"/>\n",
        "    <line x1=\"256\" y1=\"256\" x2=\"388.43\" y2=\"173.24\" stroke=\"#E4E4E7\" stroke-width=\"24.58\"/>\n",
        "  </g>\n",
        "  <circle cx=\"256\" cy=\"256\" r=\"36.86\" fill=\"#0B0B0D\"/>\n",
        "  <circle cx=\"256\" cy=\"256\" r=\"26.62\" fill=\"#F59E0B\"/>\n",
        "  <circle cx=\"256\" cy=\"256\" r=\"7.68\" fill=\"#FDE68A\"/>\n",
        "</svg>\n"
    )
}

/// Returns the Micro-tier simplified vector mark (`assets/brand/plokplok-simple.svg`, `64x64`).
///
/// Engineered for `16x16` and `24x24` favicons, taskbar slots, and small inline UI badges.
pub fn simple_svg() -> &'static str {
    concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\" width=\"64\" height=\"64\" role=\"img\" aria-label=\"PlokPlok Icon\">\n",
        "  <rect x=\"2.56\" y=\"2.56\" width=\"58.88\" height=\"58.88\" rx=\"12.95\" fill=\"#141416\"/>\n",
        "  <path d=\"M15.51 2.56h32.98c7.15 0 12.95 5.8 12.95 12.95V32H2.56V15.51c0-7.15 5.8-12.95 12.95-12.95z\" fill=\"#18181B\"/>\n",
        "  <rect x=\"2.56\" y=\"28.96\" width=\"58.88\" height=\"6.08\" fill=\"#050506\"/>\n",
        "  <g stroke=\"#F4F4F5\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n",
        "    <line x1=\"32\" y1=\"32\" x2=\"20.33\" y2=\"24.71\" stroke-width=\"7.36\"/>\n",
        "    <line x1=\"32\" y1=\"32\" x2=\"48.01\" y2=\"21.99\" stroke-width=\"6.4\"/>\n",
        "  </g>\n",
        "  <circle cx=\"32\" cy=\"32\" r=\"6.27\" fill=\"#F59E0B\"/>\n",
        "</svg>\n"
    )
}

/// Returns the horizontal brand wordmark lockup (`assets/brand/plokplok-wordmark.svg`, `360x96`).
pub fn wordmark_svg() -> &'static str {
    concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 360 96\" width=\"360\" height=\"96\" role=\"img\" aria-label=\"PlokPlok\">\n",
        "  <g transform=\"translate(12 12) scale(0.140625)\">\n",
        "    <rect x=\"30.72\" y=\"30.72\" width=\"450.56\" height=\"450.56\" rx=\"94.62\" fill=\"#141416\" stroke=\"#2A2A2E\" stroke-width=\"10\"/>\n",
        "    <rect x=\"30.72\" y=\"245\" width=\"450.56\" height=\"22\" fill=\"#050506\"/>\n",
        "    <line x1=\"256\" y1=\"256\" x2=\"162.64\" y2=\"197.64\" stroke=\"#E4E4E7\" stroke-width=\"32\" stroke-linecap=\"round\"/>\n",
        "    <line x1=\"256\" y1=\"256\" x2=\"388.43\" y2=\"173.24\" stroke=\"#E4E4E7\" stroke-width=\"26\" stroke-linecap=\"round\"/>\n",
        "    <circle cx=\"256\" cy=\"256\" r=\"36\" fill=\"#0B0B0D\"/>\n",
        "    <circle cx=\"256\" cy=\"256\" r=\"26\" fill=\"#F59E0B\"/>\n",
        "  </g>\n",
        "  <text x=\"104\" y=\"60\" fill=\"#F4F4F5\" font-family=\"Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif\" font-size=\"42\" font-weight=\"700\" letter-spacing=\"-1.2\">PlokPlok</text>\n",
        "  <circle cx=\"292\" cy=\"54\" r=\"4.5\" fill=\"#F59E0B\"/>\n",
        "</svg>\n"
    )
}
