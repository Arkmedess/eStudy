import 'package:material_ui/material_ui.dart';

import 'tokens.dart';

/// `ThemeData` do app para o modo claro ou escuro.
ThemeData studyTheme(Brightness brightness) {
  final c = brightness == Brightness.light ? StudyColors.light : StudyColors.dark;
  final shape = RoundedRectangleBorder(borderRadius: BorderRadius.circular(Radii.control));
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
      border: _outline(c.border),
      enabledBorder: _outline(c.border),
      focusedBorder: _outline(c.accent, width: 1.5),
    ),
    navigationBarTheme: NavigationBarThemeData(
      height: 64,
      elevation: 0,
      backgroundColor: c.panel,
      surfaceTintColor: Colors.transparent,
      indicatorColor: c.accentSubtle,
      iconTheme: WidgetStateProperty.resolveWith(
        (states) => IconThemeData(color: states.contains(WidgetState.selected) ? c.text : c.muted),
      ),
      labelTextStyle: WidgetStateProperty.resolveWith(
        (states) => text.labelSmall!.copyWith(
          color: states.contains(WidgetState.selected) ? c.text : c.muted,
        ),
      ),
    ),
    snackBarTheme: SnackBarThemeData(
      behavior: SnackBarBehavior.floating,
      backgroundColor: c.text,
      contentTextStyle: text.bodyMedium!.copyWith(color: c.bg),
      actionTextColor: c.bg,
      shape: shape,
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
    ),
  );
}

OutlineInputBorder _outline(Color color, {double width = 1}) => OutlineInputBorder(
  borderRadius: BorderRadius.circular(Radii.control),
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
  TextStyle serif(double size) => TextStyle(
    fontFamily: Fonts.serif,
    fontSize: size,
    fontWeight: FontWeight.w500,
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
    headlineMedium: serif(FontSizes.xl2),
    titleLarge: serif(FontSizes.xl),
    titleMedium: sans(FontSizes.lg, FontWeight.w600),
    titleSmall: sans(FontSizes.base, FontWeight.w600),
    bodyLarge: sans(FontSizes.md, FontWeight.w400),
    bodyMedium: sans(FontSizes.base, FontWeight.w400),
    bodySmall: sans(FontSizes.sm, FontWeight.w400, c.muted),
    labelLarge: sans(FontSizes.md, FontWeight.w600).copyWith(color: null),
    labelSmall: sans(FontSizes.xs, FontWeight.w500, c.muted),
  );
}
