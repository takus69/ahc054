import optuna
from simulator import run_simulate


def objective(trial):
    param1 = trial.suggest_float("param1", 0.0, 2.0)
    param2 = trial.suggest_float("param2", 0.0, 2.0)
    param3 = trial.suggest_float("param3", 0.0, 2.0)
    params = [param1, param2, param3]

    return run_simulate(1, params, True)


study = optuna.create_study(direction="maximize")
study.optimize(objective, n_trials=2)
