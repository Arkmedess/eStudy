const _weekdays = [
  'segunda-feira',
  'terça-feira',
  'quarta-feira',
  'quinta-feira',
  'sexta-feira',
  'sábado',
  'domingo',
];

const _months = [
  'janeiro',
  'fevereiro',
  'março',
  'abril',
  'maio',
  'junho',
  'julho',
  'agosto',
  'setembro',
  'outubro',
  'novembro',
  'dezembro',
];

/// `30 de dezembro`.
String dayAndMonth(DateTime day) => '${day.day} de ${_months[day.month - 1]}';

/// `quarta-feira`.
String weekday(DateTime day) => _weekdays[day.weekday - 1];

/// Dia de uma tarefa, contado a partir de hoje.
String relativeDay(int days, DateTime today) => switch (days) {
  -1 => 'ontem',
  0 => 'hoje',
  1 => 'amanhã',
  < 0 => 'há ${-days} dias',
  < 7 => weekday(DateTime(today.year, today.month, today.day + days)).split('-').first,
  _ => dayAndMonth(DateTime(today.year, today.month, today.day + days)),
};

/// `14:00` a partir do minuto do dia.
String clockTime(int minuteOfDay) =>
    '${'${minuteOfDay ~/ 60}'.padLeft(2, '0')}:${'${minuteOfDay % 60}'.padLeft(2, '0')}';
