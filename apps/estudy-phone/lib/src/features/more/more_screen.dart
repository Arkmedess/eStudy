import 'package:material_ui/material_ui.dart';

import '../../shared/panel.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Uma entrada da aba Mais.
class MoreEntry {
  const MoreEntry(this.title, this.detail, this.glyph, this.color, this.open);

  final String title;
  final String detail;
  final Glyph glyph;

  /// Posição na paleta de categorias.
  final int color;
  final WidgetBuilder open;
}

/// O que não cabe na barra de baixo.
class MoreScreen extends StatelessWidget {
  const MoreScreen({required this.tiles, required this.rows, super.key});

  final List<MoreEntry> tiles;
  final List<MoreEntry> rows;

  @override
  Widget build(BuildContext context) => StudyPage(
    title: 'Mais',
    children: [
      LayoutBuilder(
        builder: (context, box) {
          final single = MediaQuery.textScalerOf(context).scale(1) > 1.5;
          final width = single ? box.maxWidth : (box.maxWidth - Space.s2) / 2;
          return Wrap(
            spacing: Space.s2,
            runSpacing: Space.s2,
            children: [for (final entry in tiles) SizedBox(width: width, child: _Tile(entry))],
          );
        },
      ),
      const SizedBox(height: Space.s3),
      Panel(
        children: [
          for (final entry in rows)
            ItemRow(
              title: entry.title,
              detail: entry.detail,
              leading: IconBadge(entry.glyph, tone: StudyColors.of(context).category(entry.color)),
              trailing: StudyIcon(Glyph.next, size: 18, color: StudyColors.of(context).muted),
              onTap: () => openPage(context, entry.title, Builder(builder: entry.open)),
            ),
        ],
      ),
    ],
  );
}

class _Tile extends StatelessWidget {
  const _Tile(this.entry);

  final MoreEntry entry;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    return MergeSemantics(
      child: Semantics(
        button: true,
        child: Material(
          color: c.card,
          borderRadius: BorderRadius.circular(c.cardRadius),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: () => openPage(context, entry.title, Builder(builder: entry.open)),
            child: Padding(
              padding: const EdgeInsets.all(Space.s3),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  IconBadge(entry.glyph, tone: c.category(entry.color)),
                  const SizedBox(height: Space.s2),
                  Text(entry.title, style: text.titleSmall),
                  Text(entry.detail, style: text.bodySmall),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
