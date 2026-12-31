import 'package:material_ui/material_ui.dart';

import '../../bridge/api/cloud.dart';
import '../../shared/dates.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Cópias do banco: as automáticas do aparelho e a que vai para o Drive ou o computador.
class CopiesPanel extends StatelessWidget {
  const CopiesPanel({required this.study, super.key});

  final Study study;

  /// Quantas mostrar; as outras continuam guardadas.
  static const _shown = 4;

  Future<void> _takeOut(BuildContext context) async {
    var kept = false;
    final done = await attempt(context, () async {
      final path = await study.core.copyNow(now: study.now);
      final today = study.clock().toIso8601String().substring(0, 10);
      kept = await study.device.saveOutside(path: path, name: 'estudy-$today.db');
      study.refresh();
    });
    if (done && kept && context.mounted) tell(context, 'Cópia guardada.');
  }

  Future<void> _bringIn(BuildContext context) async {
    String? path;
    final picked = await attempt(context, () async => path = await study.device.pickFile());
    if (!picked || path == null || !context.mounted) return;
    await _restore(context, path!, 'a cópia escolhida');
  }

  Future<void> _restore(BuildContext context, String path, String name) async {
    final sure = await confirm(
      context,
      title: 'Restaurar $name?',
      hint: 'O que está no app agora vira outra cópia antes, então dá para desfazer.',
      action: 'Restaurar',
    );
    if (!sure || !context.mounted) return;
    final done = await attempt(
      context,
      () => study.change((core, now) => core.restore(path: path, now: now)),
    );
    if (done && context.mounted) tell(context, 'Pronto, os dados voltaram.');
  }

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final next = StudyIcon(Glyph.next, size: 18, color: c.muted);
    return Column(
      children: [
        Panel(
          title: 'Levar ou trazer',
          children: [
            ItemRow(
              title: 'Guardar fora do celular',
              detail: 'no Drive ou em outro app; o arquivo vai sem senha',
              leading: IconBadge(Glyph.cloud, tone: c.category(2)),
              trailing: next,
              onTap: () => _takeOut(context),
            ),
            ItemRow(
              title: 'Trazer uma cópia',
              detail: 'daqui, do Drive ou do computador',
              leading: IconBadge(Glyph.archive, tone: c.category(3)),
              trailing: next,
              onTap: () => _bringIn(context),
            ),
          ],
        ),
        Loaded(
          study: study,
          load: study.core.copies,
          builder: (context, copies) => Panel(
            title: 'Neste celular',
            trailing: 'uma por dia',
            children: [
              if (study.core.dailyCopyFailed())
                const PanelText(
                  'A cópia de hoje não pôde ser feita. Veja se falta espaço no aparelho.',
                ),
              if (copies.isEmpty) const PanelText('A primeira é feita ao abrir o app amanhã.'),
              for (final copy in copies.take(_shown)) _copy(context, copy),
            ],
          ),
        ),
      ],
    );
  }

  Widget _copy(BuildContext context, CopyItem copy) {
    final at = DateTime.fromMillisecondsSinceEpoch(copy.takenAt * 1000, isUtc: true);
    final when = '${dayAndMonth(at)}, ${clockTime(at.hour * 60 + at.minute)}';
    final size = copy.bytes < 1024 * 1024
        ? '${(copy.bytes / 1024).ceil()} KB'
        : '${(copy.bytes / (1024 * 1024)).toStringAsFixed(1).replaceAll('.', ',')} MB';
    return ItemRow(
      title: when,
      detail: '${copy.automatic ? 'automática' : 'feita por você'} · $size',
      trailing: TextButton(
        onPressed: () => _restore(context, copy.path, when),
        child: const Text('Restaurar'),
      ),
    );
  }
}
