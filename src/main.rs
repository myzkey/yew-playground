use yew::prelude::*;

// カウンターコンポーネント
#[function_component(Counter)]
fn counter() -> Html {
    let count = use_state(|| 0);

    let increment = {
        let count = count.clone();
        Callback::from(move |_| count.set(*count + 1))
    };

    let decrement = {
        let count = count.clone();
        Callback::from(move |_| count.set(*count - 1))
    };

    let reset = {
        let count = count.clone();
        Callback::from(move |_| count.set(0))
    };

    html! {
        <div class="container">
            <h2>{"カウンター"}</h2>
            <div class="counter">{ *count }</div>
            <div>
                <button onclick={decrement}>{ "-1" }</button>
                <button onclick={reset}>{ "リセット" }</button>
                <button onclick={increment}>{ "+1" }</button>
            </div>
        </div>
    }
}

// Todoアイテムの構造体
#[derive(Clone, PartialEq)]
struct TodoItem {
    id: usize,
    text: String,
    completed: bool,
}

// Todoリストコンポーネント
#[function_component(TodoList)]
fn todo_list() -> Html {
    let todos = use_state(Vec::<TodoItem>::new);
    let input_value = use_state(String::new);
    let next_id = use_state(|| 1usize);

    let on_input = {
        let input_value = input_value.clone();
        Callback::from(move |e: InputEvent| {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            input_value.set(input.value());
        })
    };

    let add_todo = {
        let todos = todos.clone();
        let input_value = input_value.clone();
        let next_id = next_id.clone();
        move || {
            if !input_value.is_empty() {
                let mut new_todos = (*todos).clone();
                new_todos.push(TodoItem {
                    id: *next_id,
                    text: (*input_value).clone(),
                    completed: false,
                });
                todos.set(new_todos);
                next_id.set(*next_id + 1);
                input_value.set(String::new());
            }
        }
    };

    let on_add = {
        let add_todo = add_todo.clone();
        Callback::from(move |_: MouseEvent| {
            add_todo();
        })
    };

    let on_keypress = {
        let add_todo = add_todo.clone();
        Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Enter" {
                add_todo();
            }
        })
    };

    let toggle_todo = {
        let todos = todos.clone();
        Callback::from(move |id: usize| {
            let new_todos: Vec<TodoItem> = (*todos)
                .iter()
                .map(|todo| {
                    if todo.id == id {
                        TodoItem {
                            completed: !todo.completed,
                            ..todo.clone()
                        }
                    } else {
                        todo.clone()
                    }
                })
                .collect();
            todos.set(new_todos);
        })
    };

    let delete_todo = {
        let todos = todos.clone();
        Callback::from(move |id: usize| {
            let new_todos: Vec<TodoItem> = (*todos)
                .iter()
                .filter(|todo| todo.id != id)
                .cloned()
                .collect();
            todos.set(new_todos);
        })
    };

    html! {
        <div class="container" style="margin-top: 20px;">
            <h2>{"Todoリスト"}</h2>
            <div style="margin-bottom: 20px;">
                <input
                    type="text"
                    placeholder="新しいタスクを入力..."
                    value={(*input_value).clone()}
                    oninput={on_input}
                    onkeypress={on_keypress}
                />
                <button onclick={on_add}>{"追加"}</button>
            </div>
            <div>
                { for todos.iter().map(|todo| {
                    let id = todo.id;
                    let toggle = {
                        let toggle_todo = toggle_todo.clone();
                        Callback::from(move |_| toggle_todo.emit(id))
                    };
                    let delete = {
                        let delete_todo = delete_todo.clone();
                        Callback::from(move |_| delete_todo.emit(id))
                    };
                    let class = if todo.completed { "todo-item completed" } else { "todo-item" };
                    html! {
                        <div class={class}>
                            <input
                                type="checkbox"
                                checked={todo.completed}
                                onchange={toggle}
                            />
                            <span style="flex: 1;">{ &todo.text }</span>
                            <button onclick={delete} style="background-color: #dc3545;">{"削除"}</button>
                        </div>
                    }
                })}
            </div>
            <p style="color: #666; margin-top: 10px;">
                { format!("合計: {} タスク / 完了: {} タスク",
                    todos.len(),
                    todos.iter().filter(|t| t.completed).count()
                )}
            </p>
        </div>
    }
}

// メインアプリコンポーネント
#[function_component(App)]
fn app() -> Html {
    html! {
        <>
            <h1>{"Yew Frontend サンプル"}</h1>
            <Counter />
            <TodoList />
        </>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
