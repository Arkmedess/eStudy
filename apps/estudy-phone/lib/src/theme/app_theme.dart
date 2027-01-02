import 'package:material_ui/material_ui.dart';

import 'palettes.dart';
import 'tokens.dart';

/// `ThemeData` do app para o modo claro ou escuro.
///
/// Tema que este app ainda não conhece vira o de oliva.
ThemeData studyTheme(Brightness brightness, [String name = 'oliva']) {
  final (light, dark) = palettes[name] ?? palettes['oliva']!;
  final c = brightness == Brightness.light ? light : dark;
  final shape = RoundedRectangleBorder(borderRadius: BorderRadius.circular(c.controlRadius));
  const minTouch = Size(Space.touch, Space.touch);
  final text = _textTheme(c);
  return ThemeData(
    brightness: brightness,
    fontFamily: Fonts.sans,
    scaffoldBackgroundColor: c.bg,
    colorScheme: ColorScheme(
      brightness: brightness,
      primary: c.accent,
      onPrimary: c.onAccent,
      secondary: c.accent,
      onSecondary: c.onAccent,
      secondaryContainer: c.accentSubtle,
      onSecondaryContainer: c.text,
      error: c.danger,
      onError: c.onAccent,
      surface: c.card,
      onSurface: c.text,
      onSurfaceVariant: c.muted,
      outline: c.muted,
    ),
    textTheme: text,
    splashFactory: InkRipple.splashFactory,
    extensions: [c],
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        minimumSize: minTouch,
        shape: shape,
        textStyle: text.labelLarge,
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(minimumSize: minTouch, shape: shape, textStyle: text.labelLarge),
    ),
    inputDecorationTheme: InputDecorationThemeData(
      filled: true,
      fillColor: c.card,
      hintStyle: text.bodyLarge!.copyWith(color: c.muted),
      contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 14),
      border: _outline(c, c.border),
      enabledBorder: _outline(c, c.border),
      focusedBorder: _outline(c, c.accent, width: 1.5),
    ),
    navigationBarTheme: NavigationBarThemeData(
      height: 68,
      elevation: 0,
      backgroundColor: c.panel,
      surfaceTintColor: Colors.transparent,
      indicatorColor: c.accent,
      iconTheme: WidgetStateProperty.resolveWith(
        (states) =>
            IconThemeData(color: states.contains(WidgetState.selected) ? c.onAccent : c.muted),
      ),
      labelTextStyle: WidgetStateProperty.resolveWith(
        (states) => states.contains(WidgetState.selected)
            ? text.labelSmall!.copyWith(color: c.text, fontWeight: FontWeight.w600)
            : text.labelSmall!,
      ),
    ),
    snackBarTheme: SnackBarThemeData(
      behavior: SnackBarBehavior.floating,
      backgroundColor: c.text,
      contentTextStyle: text.bodyMedium!.copyWith(color: c.bg),
      actionTextColor: c.bg,
      shape: shape,
    ),
    sliderTheme: SliderThemeData(
      activeTrackColor: c.accent,
      inactiveTrackColor: c.border,
      thumbColor: c.accent,
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
    ),
  );
}

OutlineInputBorder _outline(StudyColors c, Color color, {double width = 1}) => OutlineInputBorder(
  borderRadius: BorderRadius.circular(c.controlRadius),
  borderSide: BorderSide(color: color, width: width),
);

TextTheme _textTheme(StudyColors c) {
  TextStyle sans(double size, FontWeight weight, [Color? color]) => TextStyle(
    fontFamily: Fonts.sans,
    fontSize: size,
    fontWeight: weight,
    height: 1.35,
    letterSpacing: 0,
    color: color ?? c.text,
  );
  TextStyle title(double size) => TextStyle(
    fontFamily: c.titleFont,
    fontSize: size * c.titleRatio,
    fontWeight: c.titleFont == Fonts.sans ? FontWeight.w700 : FontWeight.w500,
    height: 1.2,
    letterSpacing: 0,
    color: c.text,
  );
  return TextTheme(
    displayLarge: TextStyle(
      fontFamily: Fonts.mono,
      fontSize: FontSizes.heroTimer,
      fontWeight: FontWeight.w500,
      height: 1.1,
      letterSpacing: 0,
      color: c.text,
    ),
    headlineMedium: title(FontSizes.xl2),
    titleLarge: title(FontSizes.xl),
    titleMedium: sans(FontSizes.lg, FontWeight.w600),
    titleSmall: sans(FontSizes.base, FontWeight.w600),
    bodyLarge: sans(FontSizes.md, FontWeight.w400),
    bodyMedium: sans(FontSizes.base, FontWeight.w400),
    bodySmall: sans(FontSizes.sm, FontWeight.w400, c.muted),
    labelLarge: sans(FontSizes.md, FontWeight.w600).copyWith(color: null),
    labelSmall: sans(FontSizes.xs, FontWeight.w500, c.muted),
  );
}
