import 'package:material_ui/material_ui.dart';

/// Espaços do DESIGN.md §2.1, na grade de 4.
abstract final class Space {
  static const s1 = 4.0;
  static const s2 = 8.0;
  static const s3 = 12.0;
  static const s4 = 16.0;
  static const s5 = 20.0;
  static const s6 = 24.0;
  static const s8 = 32.0;

  /// Menor lado de uma área de toque.
  static const touch = 48.0;
}

/// Tamanhos de letra do DESIGN.md §2.2.
abstract final class FontSizes {
  static const xs = 12.5;
  static const sm = 13.5;
  static const base = 14.5;
  static const md = 15.5;
  static const lg = 17.0;
  static const xl = 20.0;
  static const xl2 = 26.0;
  static const heroTimer = 54.0;
}

/// Famílias embutidas no app.
abstract final class Fonts {
  static const sans = 'DM Sans';
  static const serif = 'Newsreader';
  static const mono = 'JetBrains Mono';
}

/// Cor de uma categoria: a viva, para traço e texto, e a pastel, para fundo.
@immutable
class CategoryTone {
  const CategoryTone(this.solid, this.chip);

  final Color solid;
  final Color chip;

  static CategoryTone lerp(CategoryTone a, CategoryTone b, double t) =>
      CategoryTone(Color.lerp(a.solid, b.solid, t)!, Color.lerp(a.chip, b.chip, t)!);
}

/// O que um tema muda; as paletas de `crates/estudy-ui-kit/src/theme.rs` estão em `palettes.dart`.
@immutable
class StudyColors extends ThemeExtension<StudyColors> {
  const StudyColors({
    required this.bg,
    required this.panel,
    required this.card,
    required this.border,
    required this.text,
    required this.muted,
    required this.accent,
    required this.onAccent,
    required this.accentSubtle,
    required this.vivid,
    required this.success,
    required this.warning,
    required this.danger,
    required this.categories,
    required this.cardRadius,
    required this.controlRadius,
    required this.titleFont,
    required this.titleRatio,
  });

  final Color bg;
  final Color panel;
  final Color card;
  final Color border;
  final Color text;
  final Color muted;
  final Color accent;
  final Color onAccent;
  final Color accentSubtle;
  final Color vivid;
  final Color success;
  final Color warning;
  final Color danger;

  /// Sálvia, terracota, ardósia, ocre, lavanda, musgo e coral, na ordem de `CategoryColor::ALL`.
  final List<CategoryTone> categories;

  /// Raio dos cartões e o de botões e campos; cada tema tem os seus.
  final double cardRadius;
  final double controlRadius;

  /// Letra dos títulos e quanto ela encolhe: a de máquina é mais larga.
  final String titleFont;
  final double titleRatio;

  static StudyColors of(BuildContext context) => Theme.of(context).extension<StudyColors>()!;

  CategoryTone category(int index) => categories[index % categories.length];

  // Um tema é trocado inteiro: não há variação a copiar.
  @override
  StudyColors copyWith() => this;

  @override
  StudyColors lerp(StudyColors? other, double t) {
    if (other == null) return this;
    Color mix(Color a, Color b) => Color.lerp(a, b, t)!;
    return StudyColors(
      bg: mix(bg, other.bg),
      panel: mix(panel, other.panel),
      card: mix(card, other.card),
      border: mix(border, other.border),
      text: mix(text, other.text),
      muted: mix(muted, other.muted),
      accent: mix(accent, other.accent),
      onAccent: mix(onAccent, other.onAccent),
      accentSubtle: mix(accentSubtle, other.accentSubtle),
      vivid: mix(vivid, other.vivid),
      success: mix(success, other.success),
      warning: mix(warning, other.warning),
      danger: mix(danger, other.danger),
      categories: [
        for (var i = 0; i < categories.length; i++)
          CategoryTone.lerp(categories[i], other.categories[i], t),
      ],
      cardRadius: cardRadius + (other.cardRadius - cardRadius) * t,
      controlRadius: controlRadius + (other.controlRadius - controlRadius) * t,
      titleFont: t < 0.5 ? titleFont : other.titleFont,
      titleRatio: t < 0.5 ? titleRatio : other.titleRatio,
    );
  }
}

/// A cor no formato que os desenhos do núcleo entendem.
String hexOf(Color color) => '#${(color.toARGB32() & 0xFFFFFF).toRadixString(16).padLeft(6, '0')}';
