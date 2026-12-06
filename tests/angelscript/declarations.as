// Every kind of declaration AngelScript has.
namespace Game {
    enum Team { Red, Blue = 2, Neutral }
    enum Small : int8 { A, B }
    funcdef void Callback(int value);
    typedef float real;
    const int MAX = 12;
    interface IDamageable { void takeDamage(float); }

    shared class Unit : IDamageable {
        private float hp;
        protected int id = 3;
        Unit() { hp = 1; }
        Unit(float hp) { this.hp = hp; }
        ~Unit() {}
        float health {
            get const { return hp; }
            set { hp = value; }
        }
        void takeDamage(float amount) override { hp -= amount; }
        bool opEquals(const Unit@ other) const {
            return other !is null && other.hp == hp;
        }
    }

    namespace Inner {
        int depth = 2;
    }
}

abstract class Base {
    void f() {}
    int g(int a, int b = 2) final { return a + b; }
}
final class Leaf : Base {
    void f() override { Base::f(); }
}
mixin class Mix {
    int mixed;
}
class WithMix : Mix {
    WithMix() { mixed = 1; }
}
external shared class Ext;
shared interface ISh {}

import void ext(int) from "other_module";

int globalA = 1, globalB;
array<int> numbers = {1, 2, 3};
int[] old;
array<array<int>> nested;
const string NAME = "a" "b";
Game::Team team = Game::Red;

void overload(int a) {}
void overload(float a) {}
int &refReturn(int &inout x) { return x; }
void params(const int &in a, int &out b, Game::Unit@ u, const Game::Unit@ const c, ?&in any) { b = a; }
