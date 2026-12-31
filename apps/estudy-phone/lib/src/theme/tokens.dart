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

/// Raios do DESIGN.md §2.1.
abstract final class Radii {
  static const card = 16.0;
  static const control = 10.0;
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

/// Cores do tema Oliva Orgânico (`crates/estudy-ui-kit/src/theme.rs`).
///
/// É o único arquivo do app com cor escrita em número.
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

  static const light = StudyColors(
    bg: Color(0xFFF6F3EC),
    panel: Color(0xFFE8E3D8),
    card: Color(0xFFFFFFFF),
    border: Color(0x161F2620),
    text: Color(0xFF111612),
    muted: Color(0xFF475449),
    accent: Color(0xFF374C3B),
    onAccent: Color(0xFFFFFFFF),
    accentSubtle: Color(0x1F374C3B),
    vivid: Color(0xFF5D8A55),
    success: Color(0xFF0F612E),
    warning: Color(0xFF843706),
    danger: Color(0xFFA61717),
    categories: [
      CategoryTone(Color(0xFF345B40), Color(0xFFCFE6C9)),
      CategoryTone(Color(0xFF913A23), Color(0xFFF7D2C4)),
      CategoryTone(Color(0xFF375469), Color(0xFFCDE0F1)),
      CategoryTone(Color(0xFF754B0C), Color(0xFFF8E0AC)),
      CategoryTone(Color(0xFF5A4970), Color(0xFFE1D5F4)),
      CategoryTone(Color(0xFF2C4734), Color(0xFFC4E3D2)),
      CategoryTone(Color(0xFF923528), Color(0xFFFBD0C9)),
    ],
  );

  static const dark = StudyColors(
    bg: Color(0xFF10120F),
    panel: Color(0xFF161915),
    card: Color(0xFF222720),
    border: Color(0x1CFFFFFF),
    text: Color(0xFFF6F9F4),
    muted: Color(0xFFC9D3C6),
    accent: Color(0xFFB2C9A8),
    onAccent: Color(0xFF10120F),
    accentSubtle: Color(0x33B2C9A8),
    vivid: Color(0xFF7CAB72),
    success: Color(0xFF5BE48F),
    warning: Color(0xFFFCC738),
    danger: Color(0xFFFB8585),
    categories: [
      CategoryTone(Color(0xFF96CFA5), Color(0xFF2C4A36)),
      CategoryTone(Color(0xFFF0A28C), Color(0xFF583329)),
      CategoryTone(Color(0xFF9BC2DE), Color(0xFF284258)),
      CategoryTone(Color(0xFFF0C67A), Color(0xFF54421C)),
      CategoryTone(Color(0xFFC5B5DF), Color(0xFF403660)),
      CategoryTone(Color(0xFF8CC79C), Color(0xFF214839)),
      CategoryTone(Color(0xFFF2AB9E), Color(0xFF5A302B)),
    ],
  );

  static StudyColors of(BuildContext context) => Theme.of(context).extension<StudyColors>()!;

  CategoryTone category(int index) => categories[index % categories.length];

  // O tema é fixo: não há variação a copiar.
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
    );
  }
}

/// A cor no formato que os desenhos do núcleo entendem.
String hexOf(Color color) => '#${(color.toARGB32() & 0xFFFFFF).toRadixString(16).padLeft(6, '0')}';
