use serde_json::{json, Value};

use super::{http_endpoints, HttpEndpoint};

/// 注解只按简单名认，不必声明；类型要能解析。
const STUBS: &str = r#"
//- /java/util/UUID.java
package java.util;
public final class UUID {}
//- /java/time/LocalDate.java
package java.time;
public final class LocalDate {}
//- /java/time/LocalDateTime.java
package java.time;
public final class LocalDateTime {}
//- /java/math/BigDecimal.java
package java.math;
public class BigDecimal extends Number {
    public int intValue() { return 0; }
    public long longValue() { return 0; }
    public double doubleValue() { return 0; }
}
//- /java/security/Principal.java
package java.security;
public interface Principal {}
//- /org/springframework/data/domain/Pageable.java
package org.springframework.data.domain;
public interface Pageable {}
//- /org/springframework/web/multipart/MultipartFile.java
package org.springframework.web.multipart;
public interface MultipartFile {}
//- /org/springframework/ui/Model.java
package org.springframework.ui;
public interface Model {}
//- /org/springframework/http/MediaType.java
package org.springframework.http;
public class MediaType { public static final String XML = "application/xml"; }
"#;

fn endpoints(text: &str) -> Vec<HttpEndpoint> {
    let fx = test_fixture::fixture(&format!("{}{STUBS}", text.trim_start()));
    http_endpoints(&fx.db, None)
}

fn routes(text: &str) -> Vec<String> {
    let found = endpoints(text);
    let route = |e: &HttpEndpoint| format!("{} {} {}", e.methods.join("|"), e.path, e.handler);
    found.iter().map(route).collect()
}

/// `in name: type = example`，必需的带 `!`，有默认值的带 `?`。
fn parameters(endpoint: &HttpEndpoint) -> Vec<String> {
    let show = |p: &super::EndpointParameter| {
        let mark = match (p.required, &p.default) {
            (true, _) => "!",
            (_, Some(_)) => "?",
            _ => "",
        };
        format!("{} {}{mark}: {} = {}", p.place, p.name, p.ty, p.example)
    };
    endpoint.parameters.iter().map(show).collect()
}

/// `@RequestBody` 类型为 `ty` 时的示例。
fn body(ty: &str, classes: &str) -> Value {
    let text = format!(
        "//- /a/C.java\npackage a;\nimport java.util.*;\nimport java.time.*;\nimport java.math.*;\n\
         @RestController class C {{ @PostMapping(\"/x\") void x(@RequestBody {ty} body) {{}} }}\n{classes}\n"
    );
    endpoints(&text).remove(0).body.unwrap().example
}

#[test]
fn lists_controller_routes_only() {
    let found = routes(
        r#"
//- /a/Paths.java
package a;
interface Paths { String ROOT = "/api"; String USERS = ROOT + "/users"; }
//- /a/UserController.java
package a;
@RestController
@RequestMapping(Paths.USERS)
class UserController {
    @RequestMapping(path = {"/{id:\\d+}", "/by-id/{id}"}, method = {RequestMethod.PUT, RequestMethod.PATCH})
    void update(@PathVariable long id) {}
    @RequestMapping("/any") void any() {}
    @GetMapping("/") void slash() {}
    @GetMapping void list() {}
    @GetMapping("/files/{*rest}") void files(@PathVariable String rest) {}
}
//- /a/Meta.java
package a;
@RestController @interface ApiController {}
@ApiController class Composed { @GetMapping("/composed") void get() {} }
class NotAController { @GetMapping("/nope") void get() {} }
abstract class Base<T> { @PostMapping("/create") void create(@RequestBody T body) {} }
@RestController @RequestMapping("/orders") class Orders extends Base<Order> {}
record Order(String code) {}
//- /a/Clients.java
package a;
@FeignClient("users") interface UserClient { @GetMapping("/feign") void feign(); }
@HttpExchange("/exchange") interface Remote { @GetExchange("/get/{id}") void get(@PathVariable int id); }
@RestController class RemoteController implements Remote { public void get(int id) {} }
class RemoteStub implements Remote { public void get(int id) {} }
interface Contract { @DeleteMapping("/contract") void remove(@RequestParam String key); }
@RestController class ContractController implements Contract { public void remove(String key) {} }
"#,
    );
    assert_eq!(
        found,
        [
            "GET /api/users UserController.list",
            "GET /api/users/ UserController.slash",
            " /api/users/any UserController.any",
            "PUT|PATCH /api/users/by-id/{id} UserController.update",
            "GET /api/users/files/{rest} UserController.files",
            "PUT|PATCH /api/users/{id} UserController.update",
            "GET /composed Composed.get",
            "DELETE /contract ContractController.remove",
            "GET /exchange/get/{id} RemoteController.get",
            "POST /orders/create Orders.create",
        ]
    );
}

#[test]
fn inherits_parameters_and_binds_type_arguments() {
    let found = endpoints(
        r#"
//- /a/A.java
package a;
interface Contract<T> { @PostMapping("/c/{id}") void add(@PathVariable("id") long key, @RequestBody T body); }
@RestController class Impl implements Contract<Order> { public void add(long k, Order body) {} }
record Order(String code) {}
"#,
    );
    assert_eq!(parameters(&found[0]), ["path id!: long = 1"]);
    let body = found[0].body.as_ref().unwrap();
    assert_eq!(body.example, json!({"code": "string"}));

    let found = endpoints(
        "//- /a/B.java\npackage a;\nabstract class Base<T> { @PostMapping void add(@RequestBody T body) {} }\n\
         @RestController class B extends Base<Order> {}\nrecord Order(int n) {}\n",
    );
    let body = found[0].body.as_ref().unwrap();
    assert_eq!(
        (body.ty.as_str(), &body.example),
        ("Order", &json!({"n": 1}))
    );
}

#[test]
fn describes_media_types_and_security() {
    let found = endpoints(
        r#"
//- /a/A.java
package a;
import org.springframework.http.MediaType;
@RestController
@RequestMapping(consumes = "application/json", produces = "text/csv")
@PreAuthorize("hasRole('ADMIN')")
class A {
    @PostMapping(value = "/1", consumes = {MediaType.XML, "text/xml"}) void one(@RequestBody Object o) {}
    @Secured("ROLE_X") @PostMapping("/2") void two(@RequestBody(required = false) String o) {}
}
"#,
    );
    assert_eq!(found[0].consumes, ["application/xml", "text/xml"]);
    assert_eq!(found[0].produces, ["text/csv"]);
    let body = found[0].body.as_ref().unwrap();
    assert_eq!(
        (body.content_type.as_str(), body.required),
        ("application/xml", true)
    );
    assert_eq!(
        found[0].secured.as_deref(),
        Some("@PreAuthorize(\"hasRole('ADMIN')\")")
    );
    assert_eq!(found[1].secured.as_deref(), Some("@Secured(\"ROLE_X\")"));
    assert!(!found[1].body.as_ref().unwrap().required);
}

#[test]
fn maps_method_parameters() {
    let found = endpoints(
        r#"
//- /a/A.java
package a;
import java.util.*;
import java.time.LocalDate;
import org.springframework.data.domain.Pageable;
import org.springframework.ui.Model;
import org.springframework.web.multipart.MultipartFile;
@interface CurrentUser {}
class User { public String name; }
enum Status { OPEN, @JsonProperty("done") CLOSED }
class Filter {
    private String text; private Status status; private List<Long> ids; private Range range; private String hidden;
    public void setText(String v) {} public void setStatus(Status v) {} public void setIds(List<Long> v) {}
    public void setRange(Range v) {}
}
record Range(@NotNull LocalDate from, LocalDate to) {}
@RestController class A {
    @GetMapping("/1/{id}/{unbound}")
    void one(@PathVariable Long id, @RequestParam("q") String query, @RequestParam(required = false) Status status,
        @RequestParam(defaultValue = "10") int limit, @RequestParam Optional<String> maybe,
        @RequestParam @Nullable String nullable, @RequestParam List<Integer> ids,
        @RequestParam Map<String, String> all, @RequestHeader(name = "X-Tenant") String tenant,
        @CookieValue String session, @DateTimeFormat(pattern = "dd.MM.yyyy") @RequestParam LocalDate day,
        String plain, int primitive) {}
    @GetMapping("/2")
    void two(Pageable page, Model model, java.security.Principal who, Locale locale, @CurrentUser User user,
        @AuthenticationPrincipal User principal, @RequestAttribute String attribute, Map<String, Object> map) {}
    @GetMapping("/3") void three(Filter filter) {}
    @PostMapping("/4") void four(@ModelAttribute Range range, MultipartFile file, @RequestPart("meta") User meta) {}
}
"#,
    );
    assert_eq!(
        parameters(&found[0]),
        [
            "path id!: Long = 1",
            "path unbound!: String = string",
            "query q!: String = string",
            "query status: Status = OPEN",
            "query limit?: int = 10",
            "query maybe: String = string",
            "query nullable: String = string",
            "query ids!: List<Integer> = 1",
            "header X-Tenant!: String = string",
            "cookie session!: String = string",
            "query day!: LocalDate = 15.01.2025",
            "query plain: String = string",
            "query primitive!: int = 1",
        ]
    );
    assert_eq!(
        parameters(&found[1]),
        [
            "query page: int = 0",
            "query size: int = 20",
            "query sort: String = id,asc",
        ]
    );
    assert_eq!(
        parameters(&found[2]),
        [
            "query text: String = string",
            "query status: Status = OPEN",
            "query ids: List<Long> = 1",
            "query range.from!: LocalDate = 2025-01-15",
            "query range.to: LocalDate = 2025-01-15",
        ]
    );
    assert_eq!(
        parameters(&found[3]),
        [
            "form from!: LocalDate = 2025-01-15",
            "form to: LocalDate = 2025-01-15",
            "part file!: MultipartFile = file.txt",
            "part meta!: User = {\"name\":\"string\"}",
        ]
    );
}

#[test]
fn body_follows_jackson_properties() {
    let example = body(
        "Request",
        r#"
//- /lombok/Data.java
package lombok;
public @interface Data {}
//- /a/Request.java
package a;
import java.util.*;
class Parent { private long id; public long getId() { return id; } public void setId(long id) {} }
@lombok.Data class Request extends Parent {
    static int count;
    private String zName;
    private boolean isActive;
    @JsonProperty("mail") @Email private String email;
    @JsonIgnore private String secret;
    @JsonProperty(access = JsonProperty.Access.READ_ONLY) private String created;
    private Map<String, Inner> inner;
    private Request[] children;
    private Request parent;
}
class Inner {
    public String open; private String closed; private String viaGetter;
    public String getViaGetter() { return viaGetter; }
    @JsonIgnore public String getPassword() { return null; }
    @JsonProperty public void setPassword(String p) {}
}
"#,
    );
    let inner = json!({"open": "string", "viaGetter": "string", "password": "string"});
    let expected = json!({
        "id": 1,
        "zname": "string",
        "active": true,
        "mail": "user@example.com",
        "inner": {"key": inner},
        "children": [],
        "parent": null,
    });
    // 比较文本：顺序也要对
    assert_eq!(example.to_string(), expected.to_string());
}

#[test]
fn body_values_and_constraints() {
    let example = body(
        "Values",
        r#"
//- /a/Values.java
package a;
import java.math.*;
import java.time.*;
import java.util.*;
record Values(UUID id, BigDecimal price, LocalDateTime at, @JsonFormat(pattern = "yyyy/MM/dd HH:mm") LocalDateTime formatted,
    @Future LocalDate due, Optional<String> maybe, Set<Kind> kinds, Code code, byte[] bytes, Object anything,
    Missing missing, @Min(18) int age, @Max(0) long low, @Size(min = 8, max = 10) String password,
    @Size(max = 3) String shortText, @Positive Integer count, char letter) {}
enum Kind { @JsonProperty("first") FIRST, SECOND }
enum Code { A("a-1"); Code(String v) {} @JsonValue String value() { return null; } }
"#,
    );
    let expected = json!({
        "id": "123e4567-e89b-12d3-a456-426614174000",
        "price": 1.5,
        "at": "2025-01-15T10:30:00",
        "formatted": "2025/01/15 10:30",
        "due": "2099-01-15",
        "maybe": "string",
        "kinds": ["first"],
        "code": "a-1",
        "bytes": "c3RyaW5n",
        "anything": {},
        "missing": {},
        "age": 18,
        "low": 0,
        "password": "stringst",
        "shortText": "str",
        "count": 1,
        "letter": "a",
    });
    assert_eq!(example.to_string(), expected.to_string());
}

#[test]
fn body_generics_and_naming() {
    let classes = r#"
//- /a/Page.java
package a;
import java.util.*;
@JsonNaming(PropertyNamingStrategies.SnakeCaseStrategy.class)
class Page<T> { public List<T> pageContent; public T firstItem; public int totalPages; }
class Foo { public String fooName; }
class Bounded<T extends Foo> { public T value; }
interface Node<T extends Node<T>> { T getNext(); }
"#;
    let foo = json!({"fooName": "string"});
    assert_eq!(
        body("Page<Foo>", classes),
        json!({"page_content": [foo], "first_item": foo, "total_pages": 1})
    );
    assert_eq!(body("Bounded", classes), json!({"value": foo}));
    assert_eq!(body("List<? extends Foo>", classes), json!([foo]));
    assert_eq!(body("Map<Long, Foo>", classes), json!({"1": foo}));
    // 自己限定自己的类型参数会停下来
    assert!(body("Node<?>", classes).is_object());
}

#[test]
fn immutable_classes_use_constructor_parameters() {
    let classes = "//- /a/P.java\npackage a;\nclass P { private final int x; private final int y;\n\
        @JsonCreator P(@JsonProperty(\"px\") int x, @JsonProperty(\"py\") int other) { this.x = x; this.y = other; } }\n";
    assert_eq!(body("P", classes), json!({"px": 1, "py": 1}));
}

#[test]
fn survives_broken_code() {
    for text in [
        "@RestController class { @GetMapping( void x(@RequestParam( }",
        "@RestController class A { @GetMapping(\"/{\") void (int) {} @PostMapping(X.) void b(@RequestBody) {} }",
        "@RestController @RequestMapping(value = ) class A extends A { @GetMapping(\"/{a:{}\") Foo<> x(A a, B... b",
        "@RestController class A { @PostMapping void x(@RequestBody R r) {} } record R(R r, @Size(min = -1) String s, int",
    ] {
        endpoints(&format!("//- /A.java\n{text}\n"));
    }
}
