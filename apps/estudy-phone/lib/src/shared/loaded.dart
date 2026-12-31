import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'panel.dart';
import 'study.dart';

/// Lê do núcleo e mostra carregando, erro ou o conteúdo; relê quando algo é gravado.
class Loaded<T> extends StatefulWidget {
  const Loaded({required this.study, required this.load, required this.builder, super.key});

  final Study study;
  final Future<T> Function() load;
  final Widget Function(BuildContext context, T data) builder;

  @override
  State<Loaded<T>> createState() => _LoadedState<T>();
}

class _LoadedState<T> extends State<Loaded<T>> {
  T? _data;
  Object? _error;
  int _request = 0;

  @override
  void initState() {
    super.initState();
    widget.study.addListener(_read);
    unawaited(_read());
  }

  @override
  void dispose() {
    widget.study.removeListener(_read);
    super.dispose();
  }

  Future<void> _read() async {
    final request = ++_request;
    T? data;
    Object? error;
    try {
      data = await widget.load();
    } on Object catch (caught) {
      error = caught;
    }
    // Uma leitura mais nova já saiu: esta resposta ficou velha.
    if (!mounted || request != _request) return;
    setState(() {
      _data = data ?? _data;
      _error = error;
    });
  }

  @override
  Widget build(BuildContext context) {
    final data = _data;
    if (_error case final error?) return ProblemMessage(error: error, onRetry: _read);
    if (data == null) return const LoadingMessage();
    return widget.builder(context, data);
  }
}

/// Aviso discreto de leitura em andamento.
class LoadingMessage extends StatelessWidget {
  const LoadingMessage({super.key});

  @override
  Widget build(BuildContext context) => Center(
    child: Semantics(
      liveRegion: true,
      child: Text('Carregando…', style: Theme.of(context).textTheme.bodySmall),
    ),
  );
}

/// Erro com o que fazer a respeito.
class ProblemMessage extends StatelessWidget {
  const ProblemMessage({required this.error, required this.onRetry, super.key});

  final Object error;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) => Center(
    child: Notice(
      title: explain(error),
      hint: 'Nada foi apagado.',
      action: FilledButton(onPressed: onRetry, child: const Text('Tentar de novo')),
    ),
  );
}

/// Executa uma gravação e, se falhar, avisa no pé da tela. Diz se deu certo.
Future<bool> attempt(BuildContext context, Future<void> Function() action) async {
  final messenger = ScaffoldMessenger.of(context);
  try {
    await action();
    return true;
  } on Object catch (error) {
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(explain(error))));
    return false;
  }
}
