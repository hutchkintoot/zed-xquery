xquery version "4.0";
(:~ Lists the oldest books in data/books.xml. :)
import module namespace books = "urn:example:books" at "lib/books.xqm";

(:~ How many books to list. :)
declare variable $limit as xs:integer external := 3;

let $all := doc("data/books.xml")//book
let $oldest := books:oldest($all, $limit)
return
  <report count="{ count($oldest) }">{
    for $book in $oldest
    return <line>{ books:describe($book) }</line>
  }</report>
