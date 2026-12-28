A purse is all the coins that a [hero](/game/hero) in a [game](/game) has available to spend.

# Etymology

*Purse* goes back to the Old English [*purs*](https://en.wiktionary.org/wiki/purse), which meant a bag. The first sentence speaks of the coins and not of a bag, so the origin alone does not say what the word means here.

# Dictionary

In the dictionary, a purse can be a [bag for money](https://en.wiktionary.org/wiki/purse). It can also be [funds, or a sum of money that is offered as a prize](https://www.merriam-webster.com/dictionary/purse). The funds come closest to the sense here, because what counts is the coins that are available. The bag and the prize are not meant.

## Budget

*Budget* is a neighbor of the word. A budget is the spending that somebody plans, and a purse is what is really there. Not everybody who says *purse* means this.

# Usage

## Racing

In racing, the purse is the [prize money](https://en.wikipedia.org/wiki/Purse_distribution). This is another meaning, because the money is there to be won and not yet to be spent.

## Congress

The American Congress has the [power of the purse](https://history.house.gov/Institution/Origins-Development/Power-of-the-Purse), which is the power to tax and to spend. This is close to the meaning here, but the money belongs to a state and not to a hero.

## Fishing

In fishing, a [purse seine](https://www.fisheries.noaa.gov/national/bycatch/fishing-gear-purse-seines) is a net that is pulled shut like a bag with a drawstring. This is another meaning, because only the shape of the bag is left and there is no money in it.

# Coins

The example is a hero in World of Warcraft, in the version called Forever. In [leveling](/game/leveling), the coins are counted in copper. The purse is the limit for what the hero can spend. How tight this limit is depends on the prices.

# Vendor

A vendor is a seller in the game. The hero looks at two goods there. One is [Tough Jerky](https://zephras.com/forever/enUS/item/117), which is dried meat, and the other is [Refreshing Spring Water](https://zephras.com/forever/enUS/item/159).

## Price

Each of the two is sold in a stack of 5 pieces, and each stack costs 25 copper. This is the base price, without any discount. The purse in the example is still empty, so the coins have to come from somewhere.

# Quest

A [quest](/game/quest) is a task for a reward. The one in the example is [Wolves Across the Border](https://zephras.com/forever/enUS/quest/33). It brings no cash, but the hero can choose a reward, and one choice is the Soft Fur-lined Shoes.

## Shoes

The hero can wear the shoes or sell them. Only the sale brings coins, and it brings 7 copper. That is not enough for a stack, so the hero needs something else to sell.

# Loot

Loot is what the hero takes from an [enemy](/game/enemy) after its defeat. Here the [fight](/game/fight) is against a [young wolf](https://wowcensus.io/forever/npc/young-wolf), and the loot is a [Broken Fang](https://zephras.com/forever/enUS/item/7073). The sale of one fang brings 6 copper.

## Exact price

```rust
(price - shoes) / sale
```

This line says how many fangs the hero needs to have exactly the price of one stack. `price` is the 25 copper for the stack, `shoes` is the 7 copper for the shoes, and `sale` is the 6 copper for one fang. The result is 3 fangs.

## Chance

Whether a wolf leaves a fang is a matter of chance, and there is no guarantee. So three defeated wolves need not bring three fangs. The example goes on with a hero who has them.

# Balance

```rust
previous + income - expense
```

The balance is what the purse holds after the coins have come in and gone out. The line needs three amounts, all of them in copper.

## Previous

`previous` is what the purse held before, which is 0 copper here. What is left at the end is carried to the next level, so the purse need not be empty there.

## Income

```rust
fangs * sale + shoes
```

`income` is what the sales bring. With 3 fangs at 6 copper and the shoes at 7 copper, it is 25 copper.

## Expense

```rust
stacks * price
```

`expense` is what the purchase costs. `stacks` is how many stacks the hero attempts to buy. For either the jerky or the water, it is one stack and 25 copper. For both, it is two stacks and 50 copper.

## Attempt

With one stack, the balance is 0 copper. With both stacks, it is minus 25 copper. An attempt can be calculated in either case, but this does not mean that the hero can pay.

# Payment

```rust
balance >= 0.0
```

This line says whether the payment is possible. The sign `>=` means “at least”, so a balance of exactly zero is enough. The expense in it is only an attempt, because the question comes before the coins are gone.

## Either or both

The hero can buy either the jerky or the water. For both, there is a shortfall of 25 copper.

## Each purchase

The line has to be true for each purchase. There is no credit, so the hero cannot spend coins now that will only come in later.

## Other purchases

The same purse also pays for other things. The smith takes coins for a [repair](/game/repair), and the trainer takes them for a new rank of a [spell](/game/spell), which is another version of it. The balance shows what is possible, but not which purchase is the better one.

# Extra coin

```rust
shorter / extra
```

This line compares two purchases with different prices. It says how many seconds the hero saves for each extra coin. `shorter` is the number of seconds that the dearer purchase saves compared with the alternative. Such a saving is called [worth](/game/worth). `extra` is the difference between the two prices, and it has to be above zero.

## Equal prices

If both prices are equal, there is no extra coin, and nothing can be divided by zero. This is the case with the jerky and the water, so the line does not apply to them.

## Surplus

Coins that stay unused save no time. This changes when the hero keeps them for a larger purchase.

# Horse

A horse is such a purchase. The hero can ride one from level 40 and needs a lesson for it.

## Lesson

The lesson is called [Apprentice Riding](https://www.method.gg/wow-forever/how-to-get-a-mount-in-wow-forever-cost-requirement-and-mount-options) and costs 100 gold. Gold is another coin of the game. For a human hero, the first horse is included in the lesson. An extra horse in another colour costs 20 gold.

## Savings

Every purchase that the hero skips leaves coins for the lesson. But a skipped purchase can also be one that would have saved time.

## Plan

So the plan for the horse contains all the purchases on the way and not only the lesson. Of the plans that the purse can pay for, the hero takes the one with the fastest leveling.
