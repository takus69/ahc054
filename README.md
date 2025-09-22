# AHC054

## 考察

- 邪魔する方法
  - 確認済みマスの数。少なくなるように木を立てる
  - 回り道するように木を立てる(行ったけど、戻るは大きい)
  - 目的地が見つからないようにする
- 目的地が見つかると、その経路に木を立てられないので、一直線にゴールしてしまう
- スコア予想
  - -1の結果のスコアをまずは出す
- クラス設計
  - Judge
  - Solver
- 全部0の解答をやっと提出
  - 自分の平均61ターン, 一位の平均2,874ターン

## history

- v0: スコア計算および0のみ出力(スコア: 6,174, 予測: 7,097)

## command

- 1テストケース実行

```
cargo build
cat .\in\0000.txt | .\target\debug\ahc054.exe > .\out\0000.txt
```

- 一括実行

```
cargo build
python .\simulator.py
```

- tester

```
cargo build --release
cat .\in\0000.txt | .\tools\tester.exe .\target\release\ahc054.exe > .\out\0000.txt
```
