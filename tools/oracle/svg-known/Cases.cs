#nullable enable
using System.Collections.Generic;

/// <summary>Name, attributes of the root and content. A case whose attributes start with
/// "&lt;?xml" is the whole file.</summary>
internal static class Cases
{
    private const string Sized = "width=\"40\" height=\"30\" viewBox=\"0 0 40 30\"";
    private const string Box = "<rect x=\"5\" y=\"5\" width=\"30\" height=\"20\" fill=\"#dd2222\"/>";
    private const string Letters = "<text x=\"4\" y=\"20\" font-family=\"Liberation Sans\" font-size=\"14\" fill=\"#dddddd\"{0}>Agb</text>";
    private const string Full = "<rect width=\"40\" height=\"30\" fill=\"#ffffff\"/>";
    private const string BadPng = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAFklEQVR4nGP4z8AARAwMDP//MzAwAAAf7gP9y5pJpwAAAABJRU5ErkJggg==";

    private const string Out = "<rect x=\"-10\" y=\"5\" width=\"30\" height=\"10\" fill=\"#22aa44\"/>";
    private const string Png = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAE0lEQVR42mP4z8AAREDw/z8DAwAd8AP9ueg5QQAAAABJRU5ErkJggg==";

    private const string Hidden = "<svg display=\"none\" width=\"20\" height=\"20\">";

    private static string Inheriting => Box.Replace("/>", " display=\"inherit\"/>");

    private static string Used(string symbol) =>
        $"<symbol id=\"s\"{symbol}>{Box}</symbol><use xlink:href=\"#s\"/>" + Out;

    private static string Text(string attributes) => string.Format(Letters, attributes);

    private static string Filtered(string primitives, string space = "") =>
        $"<filter id=\"f\" x=\"0\" y=\"0\" width=\"1\" height=\"1\"{space}>{primitives}</filter>" +
        Box.Replace("/>", " filter=\"url(#f)\"/>");

    private static string Chained(string kind, string attribute, int links)
    {
        var body = "";
        for (var i = 0; i < links; i++)
        {
            var on = i == 0 ? "" : $" {attribute}=\"url(#e{i - 1})\"";
            var side = 36 - i * 8;
            var units = kind == "mask" ? " maskUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" width=\"40\" height=\"30\"" : "";
            body += $"<{kind} id=\"e{i}\"{units}{on}><rect x=\"{i * 4}\" y=\"0\" width=\"{side}\" height=\"30\" fill=\"#ffffff\"/></{kind}>";
        }
        return body + Box.Replace("/>", $" {attribute}=\"url(#e{links - 1})\"/>");
    }

    private static string Round()
    {
        var body = "";
        for (var i = 0; i < 3; i++)
            body += $"<mask id=\"c{i}\">{Full.Replace("/>", $" mask=\"url(#c{(i + 1) % 3})\"/>")}</mask>";
        return body + "<rect x=\"2\" y=\"2\" width=\"10\" height=\"10\" fill=\"#22aa44\"/>" + Box.Replace("/>", " mask=\"url(#c0)\"/>");
    }

    public static IEnumerable<(string Name, string Root, string Body)> All() => new[]
    {
        ("css_geometry_style", Sized, "<rect x=\"5\" y=\"5\" style=\"width:30px;height:20px\" fill=\"#dd2222\"/>"),
        ("css_geometry_sheet", Sized, "<style>circle{r:10px}</style><circle cx=\"20\" cy=\"15\" fill=\"#dd2222\"/>"),
        ("important", Sized, "<style>rect{fill:#22aa44 !important}</style>" + Box.Replace("fill=\"#dd2222\"", "style=\"fill:#dd2222\"")),
        ("direction_rtl", Sized, Text(" direction=\"rtl\"")),
        ("writing_mode_tb", Sized, "<text x=\"20\" y=\"2\" writing-mode=\"tb\" font-family=\"Liberation Sans\" font-size=\"12\" fill=\"#dddddd\">Agb</text>"),
        ("small_caps", Sized, Text(" font-variant=\"small-caps\"")),
        ("context_stroke", Sized, "<marker id=\"m\" markerWidth=\"4\" markerHeight=\"4\" refX=\"2\" refY=\"2\"><rect width=\"4\" height=\"4\" fill=\"context-stroke\"/></marker><path d=\"M8 15L30 15\" stroke=\"#dd2222\" stroke-width=\"3\" marker-end=\"url(#m)\"/>"),
        ("root_one_side_zero", "width=\"0\" height=\"30\" viewBox=\"0 0 40 30\"", Box),
        ("root_view_box_of_five", "viewBox=\"0 0 40 30 7\"", Box),
        ("declares_utf16", "<?xml version=\"1.0\" encoding=\"utf-16\"?>", Box),
        ("xml_1_1", "<?xml version=\"1.1\"?>", Box),
        ("reference_circle", Sized, Round()),
        ("alpha_in_eight_digits", Sized, Box.Replace("#dd2222", "#dd222240")),
        ("flood_merged", Sized, Filtered("<feFlood flood-color=\"#884422\" result=\"a\"/><feMerge><feMergeNode in=\"a\"/></feMerge>")),
        ("color_matrix_constant", Sized, Filtered("<feColorMatrix type=\"matrix\" values=\"0 0 0 0 0.5  0 0 0 0 0.5  0 0 0 0 0.5  0 0 0 1 0\"/>")),
        ("color_matrix_constant_srgb", Sized, Filtered("<feColorMatrix type=\"matrix\" values=\"0 0 0 0 0.5  0 0 0 0 0.5  0 0 0 0 0.5  0 0 0 1 0\"/>", " color-interpolation-filters=\"sRGB\"")),
        ("baseline_sub", Sized, "<text x=\"4\" y=\"14\" font-family=\"Liberation Sans\" font-size=\"16\" fill=\"#dddddd\">A<tspan baseline-shift=\"sub\">g</tspan></text>"),
        ("chained_masks", Sized, Chained("mask", "mask", 4)),
        ("chained_clips", Sized, Chained("clipPath", "clip-path", 4)),
        ("root_transform", Sized + " transform=\"translate(10 5)\"", Box),
        ("far_outside", Sized, "<rect x=\"-28\" y=\"5\" width=\"12\" height=\"10\" fill=\"#22aa44\"/>" + Box),
        ("picture_with_wrong_checksums", Sized, $"<image x=\"5\" y=\"5\" width=\"20\" height=\"20\" xlink:href=\"data:image/png;base64,{BadPng}\"/>"),
        ("text_plain", Sized, Text("")),
        ("text_decorated", Sized, Text(" text-decoration=\"underline\" letter-spacing=\"2\"")),
        ("text_on_path", Sized, "<path id=\"p\" d=\"M2 22Q20 2 38 22\" fill=\"none\"/><text font-family=\"Liberation Sans\" font-size=\"10\" fill=\"#dddddd\"><textPath xlink:href=\"#p\">along it</textPath></text>"),
        ("drop_shadow", Sized, "<filter id=\"f\"><feDropShadow dx=\"3\" dy=\"3\" stdDeviation=\"0.5\" flood-color=\"#22aa44\"/></filter>" + Box.Replace("/>", " filter=\"url(#f)\"/>")),
        ("drop_shadow_beside", Sized, "<filter id=\"f\"><feDropShadow dx=\"3\" dy=\"3\" stdDeviation=\"0.5\" flood-color=\"#22aa44\"/></filter>" + Box.Replace("/>", " filter=\"url(#f)\"/>") + "<rect width=\"4\" height=\"4\" fill=\"#ffffff\"/>"),
        ("blur", Sized, "<filter id=\"f\"><feGaussianBlur stdDeviation=\"3\"/></filter>" + Box.Replace("/>", " filter=\"url(#f)\"/>")),
        ("radial_gradient", Sized, "<radialGradient id=\"g\" fx=\"0.2\" fy=\"0.2\" r=\"0.4\" spreadMethod=\"reflect\"><stop offset=\"0\" stop-color=\"#ffffff\"/><stop offset=\"1\" stop-color=\"#dd2222\"/></radialGradient>" + Box.Replace("#dd2222", "url(#g)")),
        ("pattern_with_view_box", Sized, "<pattern id=\"p\" width=\"10\" height=\"10\" patternUnits=\"userSpaceOnUse\" viewBox=\"0 0 2 2\"><rect width=\"1\" height=\"1\" fill=\"#22aa44\"/></pattern>" + Box.Replace("#dd2222", "url(#p)")),
        ("mask_and_clip", Sized, "<mask id=\"m\"><rect width=\"20\" height=\"30\" fill=\"#ffffff\"/></mask><clipPath id=\"c\"><circle cx=\"20\" cy=\"15\" r=\"12\"/></clipPath><g mask=\"url(#m)\" clip-path=\"url(#c)\">" + Box + "</g>"),
        ("group_opacity", Sized, "<g opacity=\"0.5\">" + Box + "<circle cx=\"20\" cy=\"15\" r=\"8\" fill=\"#22aa44\"/></g>"),
        ("aspect_slice", "width=\"40\" height=\"30\" viewBox=\"0 0 20 20\" preserveAspectRatio=\"xMinYMax slice\"", "<circle cx=\"10\" cy=\"10\" r=\"10\" fill=\"#dd2222\"/>"),
        ("dashes_and_joins", Sized, "<path d=\"M4 25L14 5L24 25L36 5\" fill=\"none\" stroke=\"#dd2222\" stroke-width=\"4\" stroke-dasharray=\"9 3\" stroke-linecap=\"round\" stroke-linejoin=\"bevel\"/>"),
        ("even_odd", Sized, "<path d=\"M5 5H35V25H5ZM12 10H28V20H12Z\" fill=\"#dd2222\" fill-rule=\"evenodd\"/>"),
        ("switch_language", Sized, "<switch><rect systemLanguage=\"xx\" width=\"40\" height=\"30\" fill=\"#22aa44\"/>" + Box + "</switch>"),
        ("non_scaling_stroke", "width=\"40\" height=\"30\" viewBox=\"0 0 4 3\"", "<path d=\"M0.5 1.5H3.5\" stroke=\"#dd2222\" stroke-width=\"2\" vector-effect=\"non-scaling-stroke\"/>"),
        ("paint_order", Sized, "<rect x=\"8\" y=\"8\" width=\"24\" height=\"14\" fill=\"#dd2222\" stroke=\"#22aa44\" stroke-width=\"6\" paint-order=\"stroke\"/>"),
        ("blend_mode", Sized, Box + "<rect x=\"15\" y=\"10\" width=\"20\" height=\"15\" fill=\"#22aa44\" style=\"mix-blend-mode:screen\"/>"),
        ("overflow_hidden", Sized + " overflow=\"hidden\"", Out),
        ("overflow_hidden_style", Sized + " style=\"overflow:hidden\"", Out),
        ("overflow_hidden_capitals", Sized + " overflow=\"HIDDEN\"", Out),
        ("overflow_scroll", Sized + " overflow=\"scroll\"", Out),
        ("overflow_auto", Sized + " overflow=\"auto\"", Out),
        ("overflow_visible", Sized + " overflow=\"visible\"", Out),
        ("overflow_sheet", Sized, "<style>svg{overflow:hidden}</style>" + Out),
        ("overflow_style_wins", Sized + " overflow=\"hidden\" style=\"overflow:visible\"", Out),
        ("root_display_none", Sized + " display=\"none\"", Box),
        ("root_display_none_style", Sized + " style=\"display:none\"", Box),
        ("root_display_none_sheet", Sized, "<style>svg{display:none}</style>" + Box),
        ("nested_display_none", Sized, "<svg display=\"none\" width=\"20\" height=\"20\">" + Box + "</svg>" + Out),
        ("nested_display_none_style", Sized, "<svg style=\"display:none\" width=\"20\" height=\"20\">" + Box + "</svg>" + Out),
        ("nested_display_none_sheet", Sized, "<style>.h{display:none}</style><svg class=\"h\" width=\"20\" height=\"20\">" + Box + "</svg>" + Out),
        ("group_display_none", Sized, "<g display=\"none\">" + Box + "</g>" + Out),
        ("font_size_percent", Sized, "<g font-size=\"10\"><text x=\"4\" y=\"20\" font-family=\"Liberation Sans\" font-size=\"140%\" fill=\"#dddddd\">Agb</text></g>"),
        ("font_size_em", Sized, "<g font-size=\"10\"><text x=\"4\" y=\"20\" font-family=\"Liberation Sans\" font-size=\"1.4em\" fill=\"#dddddd\">Agb</text></g>"),
        ("font_size_keyword", Sized, "<text x=\"4\" y=\"20\" font-family=\"Liberation Sans\" font-size=\"large\" fill=\"#dddddd\">Agb</text>"),
        ("font_shorthand_quoted", Sized, "<text x=\"2\" y=\"20\" style=\"font:14px 'Liberation Mono'\" fill=\"#dddddd\">illi.il</text>"),
        ("color_in_four_digits", Sized, Box.Replace("#dd2222", "#d228")),
        ("animate_at_its_start", Sized, Box.Replace("/>", "><animate attributeName=\"x\" from=\"12\" to=\"20\" dur=\"1s\"/></rect>")),
        ("ellipse_with_one_radius", Sized, "<ellipse cx=\"20\" cy=\"15\" rx=\"12\" fill=\"#dd2222\"/>"),
        ("mask_type_alpha", Sized, "<mask id=\"m\" mask-type=\"alpha\"><rect width=\"20\" height=\"30\" fill=\"#000000\"/></mask><g mask=\"url(#m)\">" + Box + "</g>"),
        ("image_rendering_speed", Sized, $"<image x=\"5\" y=\"5\" width=\"20\" height=\"20\" image-rendering=\"optimizeSpeed\" xlink:href=\"data:image/png;base64,{Png}\"/>"),
        ("pattern_transform", Sized, "<pattern id=\"p\" width=\"10\" height=\"10\" patternUnits=\"userSpaceOnUse\" patternTransform=\"translate(3 0) rotate(30)\"><rect width=\"5\" height=\"5\" fill=\"#22aa44\"/></pattern>" + Box.Replace("#dd2222", "url(#p)")),
        ("a_display_none", Sized, "<a display=\"none\">" + Box + "</a>" + Out),
        ("a_display_none_style", Sized, "<a style=\"display:none\">" + Box + "</a>" + Out),
        ("a_display_none_sheet", Sized, "<style>a{display:none}</style><a>" + Box + "</a>" + Out),
        ("a_display_none_in_text", Sized, "<text x=\"2\" y=\"20\" font-size=\"14\" font-family=\"Liberation Sans\" fill=\"#dddddd\">A<a display=\"none\">gg</a></text>"),
        ("a_display_none_inherited", Sized, "<a display=\"none\">" + Inheriting + "</a>" + Out),
        ("use_of_hidden_symbol", Sized, Used(" display=\"none\"")),
        ("use_of_hidden_symbol_style", Sized, Used(" style=\"display:none\"")),
        ("use_of_hidden_symbol_sheet", Sized, "<style>symbol{display:none}</style>" + Used("")),
        ("nested_display_none_after_comment", Sized, "<svg style=\"/*a*/display:none\" width=\"20\" height=\"20\">" + Box + "</svg>" + Out),
        ("blend_mode_after_comment", Sized, Box + "<rect x=\"15\" y=\"10\" width=\"20\" height=\"15\" fill=\"#22aa44\" style=\"/*a*/mix-blend-mode:screen\"/>"),
        ("nested_display_none_inherited", Sized, Hidden + Inheriting + "</svg>" + Out),
        ("nested_display_none_inherited_twice", Sized, Hidden + "<g style=\"display:inherit\">" + Inheriting + "</g></svg>" + Out),
        ("nested_display_none_not_inherited", Sized, Hidden + "<g>" + Inheriting + "</g></svg>" + Out),
        ("root_display_none_inherited", Sized + " display=\"none\"", Inheriting + Out),
    };
}
