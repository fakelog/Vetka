# Команды автономной разработки Vetka (проверено runtime dry-run, 2026-12-01)

## Универсальный вход (глобальная цель)

bash .fabro/workflows/autonomous/scripts/launch.sh '<произвольная цель>'

эквивалент напрямую:
  fabro run .fabro/workflows/autonomous/workflow.toml --goal '<цель>' \
      --environment vetka-local --provider litellm --no-upgrade-check

dry-run (без LLM):
  fabro run .fabro/workflows/autonomous/workflow.toml --dry-run --no-upgrade-check --goal '<цель>'

## Возобновление прерванного запуска Fabro (любой стадии, с доказательствами)
  python3 .fabro/workflows/production/recovery/route.py <stage> <attempt>   # классификация сбоя + snapshot
  python3 .fabro/workflows/production/recovery/resume.py --record <stage> <attempt>   # durable handoff
  fabro resume <RUN>

## Классификатор вердикта рецензента (детерминированный)
  python3 .fabro/workflows/production/scripts/classify-review.py <файл вывода review>  # APPROVED/0 | CHANGES_REQUIRED/1

## Проверка полноты выполнения задач
  python3 .fabro/workflows/autonomous/scripts/completion-check.py <milestone>  # 0 = карточки задач закрыты
