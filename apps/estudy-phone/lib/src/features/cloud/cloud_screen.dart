import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/dates.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'cloud_controller.dart';
import 'copies_panel.dart';

/// O pacote só oferece o login do Google quando o projeto no Google Cloud existe:
/// `scripts/package_android.sh` liga com `ESTUDY_DRIVE=1`.
const driveReady = bool.fromEnvironment('ESTUDY_DRIVE');

/// Vínculo com o computador pelo Drive e as cópias guardadas no aparelho.
class CloudScreen extends StatelessWidget {
  const CloudScreen({
    required this.study,
    required this.controller,
    this.ready = driveReady,
    super.key,
  });

  final Study study;
  final CloudController controller;
  final bool ready;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: controller,
    builder: (context, _) => StudyPage(
      title: 'Nuvem e cópias',
      children: [
        if (ready) ...[
          _Status(controller: controller),
          if (controller.linked) _Options(controller: controller),
        ],
        CopiesPanel(study: study),
        _JournalPanel(study: study),
      ],
    ),
  );
}

/// O registro do app, para quem for ajudar com um defeito.
class _JournalPanel extends StatelessWidget {
  const _JournalPanel({required this.study});

  final Study study;

  Future<void> _takeOut(BuildContext context) async {
    var kept = false;
    final done = await attempt(context, () async {
      final path = await study.core.journalFile();
      kept = await study.device.saveOutside(path: path, name: 'estudy-registro.txt');
    });
    if (done && kept && context.mounted) tell(context, 'Registro guardado.');
  }

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    return Panel(
      children: [
        ItemRow(
          title: 'Registro do app',
          detail: 'para investigar um defeito; não leva nada do que você escreveu',
          leading: IconBadge(Glyph.journal, tone: c.category(5)),
          trailing: StudyIcon(Glyph.next, size: 18, color: c.muted),
          onTap: () => _takeOut(context),
        ),
      ],
    );
  }
}

class _Status extends StatelessWidget {
  const _Status({required this.controller});

  final CloudController controller;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final stage = controller.stage;
    return Panel(
      children: [
        const _Path(),
        Padding(
          padding: const EdgeInsets.fromLTRB(Space.s4, Space.s2, Space.s4, Space.s2),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Semantics(
                liveRegion: true,
                child: Text(_say(stage), style: text.titleSmall, textAlign: TextAlign.center),
              ),
              const SizedBox(height: Space.s1),
              Text(_more(stage), style: text.bodySmall, textAlign: TextAlign.center),
              const SizedBox(height: Space.s3),
              if (stage is CloudNeedsCode)
                _OldDevice(controller: controller, open: stage.problem != null)
              else
                FilledButton(
                  onPressed: switch (stage) {
                    CloudWorking() => null,
                    CloudFailed(signIn: true) || CloudOff() => controller.connect,
                    _ when !controller.linked => controller.connect,
                    _ => () => controller.sync(asked: true),
                  },
                  child: Text(switch (stage) {
                    CloudOff() => 'Entrar com o Google',
                    CloudWorking() => 'Sincronizando…',
                    CloudFailed() => 'Tentar de novo',
                    _ => 'Sincronizar agora',
                  }),
                ),
            ],
          ),
        ),
      ],
    );
  }

  String _say(CloudStage stage) => switch (stage) {
    CloudOff() => 'Use os mesmos dados no computador',
    CloudWorking() => 'Trocando os dados',
    CloudNeedsCode(:final problem?) => problem,
    CloudNeedsCode() => 'Abra o eStudy no outro aparelho',
    CloudWaitsWifi() => 'Esperando o Wi-Fi',
    CloudOn(at: null) => 'Vinculado',
    CloudOn(:final at?) => 'Tudo em dia · ${ago(at, controller.study.clock())}',
    CloudFailed(:final message) => message,
  };

  static String _more(CloudStage stage) => switch (stage) {
    CloudOff() =>
      'Entre com a mesma conta Google nos dois e pronto. Os dados ficam inteiros em cada um, '
          'e uma cópia vai para uma pasta do eStudy no seu Drive.',
    CloudNeedsCode() =>
      'Ele precisa da versão nova, aberta por um instante com internet. '
          'Aqui continua sozinho.',
    CloudFailed() => 'Seus dados estão guardados neste aparelho.',
    _ => 'O que muda em um aparelho aparece no outro em segundos.',
  };
}

/// Celular, Drive e computador ligados por uma linha.
class _Path extends StatelessWidget {
  const _Path();

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    Widget stop(Glyph glyph, String name, int color) => Column(
      spacing: 6,
      children: [
        IconBadge(glyph, tone: c.category(color), size: 46),
        Text(name, style: Theme.of(context).textTheme.labelSmall),
      ],
    );
    final line = Expanded(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(Space.s2, 22, Space.s2, 0),
        child: Container(height: 2, color: c.vivid),
      ),
    );
    return Padding(
      padding: const EdgeInsets.fromLTRB(Space.s5, Space.s3, Space.s5, Space.s2),
      child: ExcludeSemantics(
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            stop(Glyph.phone, 'Celular', 0),
            line,
            stop(Glyph.cloud, 'Seu Drive', 2),
            line,
            stop(Glyph.laptop, 'Computador', 3),
          ],
        ),
      ),
    );
  }
}

/// A chave digitada, para quem não consegue atualizar o outro aparelho.
class _OldDevice extends StatefulWidget {
  const _OldDevice({required this.controller, required this.open});

  final CloudController controller;
  final bool open;

  @override
  State<_OldDevice> createState() => _OldDeviceState();
}

class _OldDeviceState extends State<_OldDevice> {
  late bool _open = widget.open;

  @override
  Widget build(BuildContext context) {
    if (_open) return _CodeField(controller: widget.controller);
    return TextButton(
      onPressed: () => setState(() => _open = true),
      child: const Text('Não consigo atualizar o outro'),
    );
  }
}

class _CodeField extends StatefulWidget {
  const _CodeField({required this.controller});

  final CloudController controller;

  @override
  State<_CodeField> createState() => _CodeFieldState();
}

class _CodeFieldState extends State<_CodeField> {
  // A chave fica no controlador: errar uma letra não obriga a digitar as 24 de novo.
  late final _code = TextEditingController(text: widget.controller.typedCode);

  @override
  void dispose() {
    _code.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: [
      TextField(
        controller: _code,
        textCapitalization: TextCapitalization.characters,
        autocorrect: false,
        enableSuggestions: false,
        decoration: const InputDecoration(labelText: 'Chave do outro aparelho'),
      ),
      const SizedBox(height: Space.s1),
      Text(
        'No computador: Ajustes, Dados, Celular e nuvem, Mostrar.',
        style: Theme.of(context).textTheme.bodySmall,
      ),
      const SizedBox(height: Space.s2),
      FilledButton(
        onPressed: () {
          widget.controller.typedCode = _code.text;
          widget.controller.useCode(_code.text).ignore();
        },
        child: const Text('Vincular'),
      ),
    ],
  );
}

class _Options extends StatelessWidget {
  const _Options({required this.controller});

  final CloudController controller;

  Future<void> _showCode(BuildContext context) async {
    final code = await controller.study.core.cloudCode();
    if (code == null || !context.mounted) return;
    await showSheet<void>(
      context,
      (context) => SheetBody(
        title: 'Chave da conta',
        hint:
            'Digite-a em um aparelho com o eStudy antigo. Nos atualizados ela vai sozinha: '
            'fica na sua conta Google, e quem entra na conta consegue abrir a cópia.',
        children: [
          SelectableText(
            code,
            style: Theme.of(context).textTheme.titleLarge!.copyWith(fontFamily: Fonts.mono),
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: Space.s3),
          FilledButton(
            onPressed: () async {
              await Clipboard.setData(ClipboardData(text: code));
              if (context.mounted) Navigator.pop(context);
            },
            child: const Text('Copiar'),
          ),
        ],
      ),
    );
  }

  Future<void> _leave(BuildContext context) async {
    final sure = await confirm(
      context,
      title: 'Desvincular este celular?',
      hint: 'Seus dados continuam aqui e no Drive, mas deixam de se atualizar.',
      action: 'Desvincular',
    );
    if (sure && context.mounted) await attempt(context, controller.leave);
  }

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final next = StudyIcon(Glyph.next, size: 18, color: c.muted);
    return Panel(
      children: [
        ItemRow(
          title: 'Só no Wi-Fi',
          detail: 'economiza os dados do plano',
          leading: IconBadge(Glyph.cloud, tone: c.category(0)),
          trailing: Semantics(
            label: 'Só no Wi-Fi',
            child: Switch(
              value: controller.wifiOnly,
              onChanged: (value) => controller.setWifiOnly(value: value),
            ),
          ),
        ),
        ItemRow(
          title: 'Chave da conta',
          detail: 'só para um aparelho com o eStudy antigo',
          leading: IconBadge(Glyph.key, tone: c.category(3)),
          trailing: next,
          onTap: () => _showCode(context),
        ),
        ItemRow(title: 'Desvincular', onTap: () => _leave(context)),
      ],
    );
  }
}
