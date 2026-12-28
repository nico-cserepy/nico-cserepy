A purse is all the coins that a [hero](/game/hero) in a [game](/game) has available to spend.

# Dictionary

In the dictionary, a purse can be [a small bag for money](https://en.wiktionary.org/wiki/purse). It can also be [funds or a prize](https://www.merriam-webster.com/dictionary/purse). Funds are the nearest sense, because here the word means the coins that are available. The bag and the prize are not meant.

## Budget

A *budget* is easily confused with a purse. A budget is the spending that somebody plans, and a purse is what is really there.

# Etymology

*Purse* goes back to the Old English [*purs*](https://en.wiktionary.org/wiki/purse), which meant *bag*.

# Usage

Other people use the word as well, and none of the three examples is about a hero's coins.

## Fishing

In fishing, a [purse seine](https://www.fisheries.noaa.gov/national/bycatch/fishing-gear-purse-seines) is a net that is pulled shut like a bag with a drawstring. This is another meaning, because it comes from the shape of the bag and not from the money.

## Racing

In racing, the purse is the [prize money](https://en.wikipedia.org/wiki/Purse_distribution). This is money, too, but it is there to be won and not to be spent.

## Congress

The [power of the purse](https://history.house.gov/institution/origins-development/power-of-the-purse) is the power of Congress to tax and to spend. This comes close to the meaning here, because it is about income and expenses. But the money belongs to a state and not to a hero.

# Coins

The coins in the purse are the limit for what the hero can spend. In [leveling](/game/leveling), where the goal is the next level, they are counted in copper. The example is a hero in World of Warcraft Forever who has an empty purse and wants to buy food and water.

# Vendor

A vendor is a character who sells things for coins. This one sells food, called [Tough Jerky](https://zephras.com/forever/enUS/item/117), and water, called [Refreshing Spring Water](https://zephras.com/forever/enUS/item/159). Each comes in a stack of 5, and each stack costs 25 copper.

## Base price

The 25 copper are the base price, which is the price without a discount.

# Quest

A [quest](/game/quest) is a task with a reward. The one in the example, [Wolves Across the Border](https://zephras.com/forever/enUS/quest/33), pays no coins. Instead, the hero chooses a thing as the reward, and one choice is a pair of shoes, the Soft Fur-lined Shoes.

## Shoes

The hero can wear the shoes or sell them. In the example the hero sells them, and this brings 7 copper.

# Loot

Loot is what the hero takes from a defeated [enemy](/game/enemy). Here the hero [fights](/game/fight) against [young wolves](https://wowcensus.io/forever/npc/young-wolf) and takes [broken fangs](https://zephras.com/forever/enUS/item/7073) from them. The sale of one fang brings 6 copper.

## Chance

Loot depends on chance, so there is no guarantee that a wolf leaves a fang. The hero may have to defeat more wolves than the number of fangs that are needed.

## Fangs

```rust
(price - shoes) / sale
```

This line says how many fangs bring exactly the price of one stack, together with the shoes. `price` is the 25 copper for the stack, `shoes` is the 7 from the shoes, and `sale` is the 6 from one fang. So 18 copper are still missing, and the hero needs 3 fangs.

# Balance

```rust
previous + income - expense
```

The balance is how many coins are in the purse after the hero has earned and spent some. `previous` is what was there before, here 0.

## Income

```rust
fangs * sale + shoes
```

The income is what the hero earns. The 3 fangs bring 18 copper and the shoes bring 7, so the income is 25.

## Expense

```rust
stacks * price
```

The expense is what the hero pays. `stacks` is the number of stacks, and `price` is the 25 copper for each.

## Attempt

At first the expense is only an attempt, which the hero calculates before the payment. If the hero takes either the food or the water, `stacks` is 1 and the expense is 25, so the balance is 0. If the hero takes both, `stacks` is 2 and the expense is 50, so the balance is 25 below zero.

## Next level

The coins that are left carry over to the next level. There they are the new `previous`.

# Payment

```rust
balance >= 0.0
```

The hero can pay if this line is true. The sign `>=` means “at least”, so the purse may be empty afterwards, but the balance may not fall below zero.

## Either purchase

The hero can pay for the food or for the water. In both cases the balance is 0, so the answer is yes.

## Both

The hero cannot pay for both. There is a shortfall of 25 copper, which is the price of a whole stack.

## No credit

The line has to be true after each purchase and not only at the end. Nobody gives the hero credit, so coins that come in later do not help now.

## Other purchases

Other purchases are paid from the same purse. A smith takes coins for a [repair](/game/repair), and a trainer takes them for a new rank of a [spell](/game/spell), which is a stronger form of it. What the hero spends on one of these is missing for the others.

# Extra coin

```rust
shorter / extra
```

Sometimes one of two purchases costs more than the other. This line says how many seconds each extra coin saves. `shorter` is how many seconds the more expensive purchase saves compared with the alternative, which is the cheaper one. `extra` is the difference between the two prices, and it has to be above zero.

## Equal prices

The food and the water cost the same, so `extra` would be 0. Nobody can divide by zero, so the line does not apply to them. Then only the seconds are compared.

## Unused surplus

A surplus is what is left over after a purchase. As long as it is not used, it saves no time.

# Horse

A horse is a large purchase that the hero has to save for. At level 40, the hero can take the riding lesson, called [Apprentice Riding](https://www.method.gg/wow-forever/how-to-get-a-mount-in-wow-forever-cost-requirement-and-mount-options). It costs 100 gold, and for a human hero the first horse is included. A horse in an extra colour costs 20 gold.

## Savings

The savings for the lesson come from purchases that the hero skips. Whatever is not bought on the way stays in the purse.

## Plan

A plan contains all the purchases on the way and not only the horse. It is affordable if the hero can pay for each of them when its turn comes. Among the affordable plans, the hero takes the one with the fastest leveling.
