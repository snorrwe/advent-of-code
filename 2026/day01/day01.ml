let fname =
  try Sys.argv.(1)
  with Invalid_argument _err ->
    let () = Printf.eprintf "One argument (FILE) is required\n" in
    exit 1

let read_lines =
  let file = open_in fname in
  let result =
    try
      let try_read () = try Some (input_line file) with End_of_file -> None in
      let rec loop acc =
        match try_read () with
        | Some s -> loop (s :: acc)
        | None -> List.rev acc
      in
      loop []
    with e ->
      close_in_noerr file;
      raise e
  in
  close_in file;
  result

let part1 (nums : int list) =
  let counter = Hashtbl.create (List.length nums) in
  let _ =
    List.fold_left
      (fun c x ->
        let _ =
          try
            let count = Hashtbl.find c x in
            Hashtbl.replace c x (count + 1)
          with Not_found -> Hashtbl.replace c x 1
        in
        c)
      counter nums
  in
  List.of_seq (Hashtbl.to_seq counter)
  |> List.fast_sort (fun (_, a) (_, b) -> compare b a)
  |> List.take 3
  |> List.fold_left (fun a (b, _) -> a * b) 1

let part2 (nums : int list) =
  let counter = Hashtbl.create (List.length nums) in
  let _ =
    List.fold_left
      (fun c x ->
        let _ =
          try
            let count = Hashtbl.find c x in
            Hashtbl.replace c x (count + 1)
          with Not_found -> Hashtbl.replace c x 1
        in
        c)
      counter nums
  in
  List.of_seq (Hashtbl.to_seq counter)
  |> List.fast_sort (fun (_, a) (_, b) -> compare a b)
  |> List.take 3
  |> List.fold_left (fun a (b, _) -> a * b) 1

let nums = List.map (fun l -> int_of_string l) read_lines
let () = Printf.printf "part1 = %d\n" (part1 nums)
let () = Printf.printf "part2 = %d\n" (part2 nums)
