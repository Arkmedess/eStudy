import 'package:material_ui/material_ui.dart';

import '../../shared/panel.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Uma entrada da aba Mais.
class MoreEntry {
  const MoreEntry(this.title, this.detail, this.glyph, this.color, this.open, {this.picture});

  final String title;
  final String detail;
  final Glyph glyph;

  /// Posição na paleta de categorias.
  final int color;
  final WidgetBuilder open;

  /// Desenho do atalho, no tamanho pedido; sem ele vale o ícone.
  final Widget Function(Size size)? picture;

  void go(BuildContext context) => openPage(context, title, Builder(builder: open));
}

/// Entradas com o mesmo sentido.
typedef MoreGroup = ({String name, List<MoreEntry> entries});

/// O que não cabe na barra de baixo: a pessoa, os lugares dela e as outras telas por assunto.
class MoreScreen extends StatelessWidget {
  const MoreScreen({required this.profile, required this.places, required this.groups, super.key});

  /// Cartão da pessoa; leva ao Perfil.
  final Widget profile;

  /// Atalhos com desenho.
  final List<MoreEntry> places;
  final List<MoreGroup> groups;

  @override
  Widget build(BuildContext context) => StudyPage(
    title: 'Mais',
    children: [
      profile,
      const SizedBox(height: Space.s3),
      TileGrid(least: 140, most: 2, children: [for (final entry in places) _Place(entry)]),
      const SizedBox(height: Space.s3),
      for (final group in groups)
        Panel(
          title: group.name,
          children: [
            for (final entry in group.entries)
              ItemRow(
                title: entry.title,
                detail: entry.detail,
                leading: IconBadge(
                  entry.glyph,
                  tone: StudyColors.of(context).category(entry.color),
                ),
                trailing: StudyIcon(Glyph.next, size: 18, color: StudyColors.of(context).muted),
                onTap: () => entry.go(context),
              ),
          ],
        ),
    ],
  );
}

class _Place extends StatelessWidget {
  const _Place(this.entry);

  final MoreEntry entry;

  static const _height = 84.0;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return TapCard(
      onTap: () => entry.go(context),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          SizedBox(
            height: _height,
            child: LayoutBuilder(
              builder: (context, box) => entry.picture!(Size(box.maxWidth, _height)),
            ),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(Space.s4, Space.s2, Space.s4, Space.s3),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(entry.title, style: text.titleSmall),
                Text(entry.detail, style: text.bodySmall),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
