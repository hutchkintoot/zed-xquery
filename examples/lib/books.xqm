(:~
 : Functions for the book list in data/books.xml.
 :)
module namespace books = "urn:example:books";

declare namespace rest = "http://exquery.org/ns/restxq";

(:~ The oldest books first. :)
declare function books:oldest($books as element(book)*, $count as xs:integer) as element(book)* {
  (sort($books, (), function($b) { xs:integer($b/@year) }))[position() <= $count]
};

(:~
 : One line about a book.
 : @param $book a book element
 : @return "Title (year), by Author"
 :)
declare function books:describe($book as element(book)) as xs:string {
  $book/title || " (" || $book/@year || "), by " || $book/author
};

(:~ The book list as a web page, at /books. :)
declare
  %rest:path("/books")
  %rest:GET
  %output:method("html")
function books:page() {
  <ul>{ doc("../data/books.xml")//book ! <li>{ books:describe(.) }</li> }</ul>
};
