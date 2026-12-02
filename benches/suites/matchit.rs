use core::hint::black_box;

use crate::fixtures::matchit_routes::routes;

#[divan::bench(name = "wayfind")]
fn wayfind_default(bencher: divan::Bencher<'_, '_>) {
    let mut builder = wayfind::RouterBuilder::new();
    for (index, route) in routes!(arrows).iter().enumerate() {
        builder.insert(route, index).unwrap();
    }

    let router = builder.build();
    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let _output = black_box(router.search(black_box(path)).unwrap());
        }
    });
}

#[divan::bench(name = "wayfind_parameters")]
fn wayfind_parameters(bencher: divan::Bencher<'_, '_>) {
    let mut builder = wayfind::RouterBuilder::new();
    for (index, route) in routes!(arrows).iter().enumerate() {
        builder.insert(route, index).unwrap();
    }

    let router = builder.build();
    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let output = black_box(router.search(black_box(path)).unwrap());
            for (key, value) in output.parameters().iter() {
                black_box::<(&str, &str)>((key, value));
            }
        }
    });
}

#[divan::bench(name = "actix_router")]
fn actix_router_default(bencher: divan::Bencher<'_, '_>) {
    let mut router = actix_router::Router::<usize>::build();
    for (index, route) in routes!(brackets).iter().enumerate() {
        router.path(*route, index);
    }
    let router = router.finish();

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let mut path = actix_router::Path::new(path);
            let _output = black_box(router.recognize(black_box(&mut path)).unwrap());
        }
    });
}

#[divan::bench(name = "actix_router_parameters")]
fn actix_router_parameters(bencher: divan::Bencher<'_, '_>) {
    let mut router = actix_router::Router::<usize>::build();
    for (index, route) in routes!(brackets).iter().enumerate() {
        router.path(*route, index);
    }
    let router = router.finish();

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let mut path = actix_router::Path::new(path);
            let _output = black_box(router.recognize(black_box(&mut path)).unwrap());
            for (key, value) in path.iter() {
                black_box::<(&str, &str)>((key, value));
            }
        }
    });
}

#[divan::bench(name = "matchit")]
fn matchit_default(bencher: divan::Bencher<'_, '_>) {
    let mut router = matchit::Router::new();
    for (index, route) in routes!(brackets).iter().enumerate() {
        router.insert(*route, index).unwrap();
    }

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let _output = black_box(router.at(black_box(path)).unwrap());
        }
    });
}

#[divan::bench(name = "matchit_parameters")]
fn matchit_parameters(bencher: divan::Bencher<'_, '_>) {
    let mut router = matchit::Router::new();
    for (index, route) in routes!(brackets).iter().enumerate() {
        router.insert(*route, index).unwrap();
    }

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let output = black_box(router.at(black_box(path)).unwrap());
            for (key, value) in output.params.iter() {
                black_box::<(&str, &str)>((key, value));
            }
        }
    });
}

#[divan::bench(name = "ntex_router")]
fn ntex_router_default(bencher: divan::Bencher<'_, '_>) {
    let mut router = ntex_router::Router::<usize>::builder();
    for (index, route) in routes!(brackets).iter().enumerate() {
        router.path(*route, index);
    }
    let router = router.build();

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let mut path = ntex_router::Path::new(path);
            let _output = black_box(router.recognize(black_box(&mut path)).unwrap());
        }
    });
}

#[divan::bench(name = "ntex_router_parameters")]
fn ntex_router_parameters(bencher: divan::Bencher<'_, '_>) {
    let mut router = ntex_router::Router::<usize>::builder();
    for (index, route) in routes!(brackets).iter().enumerate() {
        router.path(*route, index);
    }
    let router = router.build();

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let mut path = ntex_router::Path::new(path);
            let _output = black_box(router.recognize(black_box(&mut path)).unwrap());
            for (key, value) in &path {
                black_box::<(&str, &str)>((key, value));
            }
        }
    });
}

#[divan::bench(name = "path_tree")]
fn path_tree_default(bencher: divan::Bencher<'_, '_>) {
    let mut router = path_tree::PathTree::new();
    for (index, route) in routes!(colon).iter().enumerate() {
        let _ = router.insert(route, index);
    }

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let _output = black_box(router.find(path).unwrap());
        }
    });
}

#[divan::bench(name = "path_tree_parameters")]
fn path_tree_parameters(bencher: divan::Bencher<'_, '_>) {
    let mut router = path_tree::PathTree::new();
    for (index, route) in routes!(colon).iter().enumerate() {
        let _ = router.insert(route, index);
    }

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let output = router.find(path).unwrap();
            for (key, value) in output.1.params_iter() {
                black_box::<(&str, &str)>((key, value));
            }
        }
    });
}

#[divan::bench(name = "route_recognizer")]
fn route_recognizer_default(bencher: divan::Bencher<'_, '_>) {
    let mut router = route_recognizer::Router::<usize>::new();
    for (index, route) in routes!(colon).iter().enumerate() {
        router.add(route, index);
    }

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let _output = black_box(router.recognize(path).unwrap());
        }
    });
}

#[divan::bench(name = "route_recognizer_parameters")]
fn route_recognizer_parameters(bencher: divan::Bencher<'_, '_>) {
    let mut router = route_recognizer::Router::<usize>::new();
    for (index, route) in routes!(colon).iter().enumerate() {
        router.add(route, index);
    }

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let output = router.recognize(path).unwrap();
            for (key, value) in output.params() {
                black_box::<(&str, &str)>((key, value));
            }
        }
    });
}

#[divan::bench(name = "xitca_router")]
fn xitca_router_default(bencher: divan::Bencher<'_, '_>) {
    let mut router = xitca_router::Router::new();
    for (index, route) in routes!(brackets).iter().enumerate() {
        router.insert(*route, index).unwrap();
    }

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let _output = black_box(router.at(path).unwrap());
        }
    });
}

#[divan::bench(name = "xitca_router_parameters")]
fn xitca_router_parameters(bencher: divan::Bencher<'_, '_>) {
    let mut router = xitca_router::Router::new();
    for (index, route) in routes!(brackets).iter().enumerate() {
        router.insert(*route, index).unwrap();
    }

    bencher.bench(|| {
        for path in black_box(routes!(literal)) {
            let output = router.at(path).unwrap();
            for (key, value) in output.params.iter() {
                black_box::<(&str, &str)>((key, value));
            }
        }
    });
}
