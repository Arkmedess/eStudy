import 'package:flutter/foundation.dart';

/// No que o próximo bloco vai: uma tarefa, uma matéria ou nada em especial.
@immutable
class FocusTarget {
  const FocusTarget.task(String id, this.title) : taskId = id, subjectId = null;

  const FocusTarget.subject(String id, this.title) : taskId = null, subjectId = id;

  final String? taskId;
  final String? subjectId;
  final String title;
}
